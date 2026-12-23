import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { elemento } from '../pilula/elemento';
import { duracao, posicao, type Ponto } from './movimento';
import './cursor.css';

/** Vai a cada alvo e clica. Sem alvos e sem fim, espera perto da pílula. */
export interface Passeio {
  casa: Ponto;
  alvos: Ponto[];
  /** Depois dos alvos, voltar para a pílula e sumir. */
  fim: boolean;
}

/** A pílula com o tubarão repete o caminho da seta com este atraso. */
const ATRASO_DA_PILULA_MS = 70;
const ESMAECER_MS = 180;
const PAUSA_APOS_CLIQUE_MS = 450;

const cursor = elemento('cursor');
const seta = elemento('seta');
const desenho = elemento('desenho-da-seta');
const tubarao = elemento('tubarao');
const anel = elemento('anel');
const reduzirMovimento = matchMedia('(prefers-reduced-motion: reduce)');

/** `null` enquanto o cursor está escondido. */
let atual: Ponto | null = null;
/** Passeios chegam um depois do outro e são feitos nessa ordem. */
let fila = Promise.resolve();
let pendentes = 0;

const esperar = (ms: number) => new Promise((pronto) => setTimeout(pronto, ms));
const mover = (alvo: HTMLElement, { x, y }: Ponto) => (alvo.style.translate = `${x}px ${y}px`);

function colocar(ponto: Ponto): void {
  mover(seta, ponto);
  mover(tubarao, ponto);
}

async function aparecer(visivel: boolean): Promise<void> {
  cursor.classList.toggle('visivel', visivel);
  await esperar(ESMAECER_MS);
}

function deslizar(de: Ponto, para: Ponto): Promise<void> {
  const total = duracao(de, para) + ATRASO_DA_PILULA_MS;
  return new Promise((pronto) => {
    let inicio: number | undefined;
    const quadro = (agora: number) => {
      inicio ??= agora;
      const tempo = agora - inicio;
      mover(seta, posicao(de, para, tempo));
      mover(tubarao, posicao(de, para, tempo - ATRASO_DA_PILULA_MS));
      if (tempo < total) requestAnimationFrame(quadro);
      else pronto();
    };
    requestAnimationFrame(quadro);
  });
}

/** Sem movimento: some num lugar e aparece no outro. */
async function ir(de: Ponto, para: Ponto): Promise<void> {
  if (!reduzirMovimento.matches) return deslizar(de, para);
  await aparecer(false);
  colocar(para);
  await aparecer(true);
}

function clicar(ponto: Ponto): void {
  mover(anel, ponto);
  const calmo = reduzirMovimento.matches;
  const circulo = anel.firstElementChild!;
  circulo.animate(
    [
      { opacity: 0.9, scale: calmo ? 1 : 0.25 },
      { opacity: 0, scale: 1 },
    ],
    { duration: 420, easing: 'ease-out' },
  );
  if (!calmo) desenho.animate([{ scale: 1 }, { scale: 0.82 }, { scale: 1 }], { duration: 200, easing: 'ease-in-out' });
}

async function irAte(destino: Ponto): Promise<void> {
  if (!atual) return;
  if (atual.x !== destino.x || atual.y !== destino.y) await ir(atual, destino);
  atual = destino;
}

async function passear({ casa, alvos, fim }: Passeio): Promise<void> {
  // Um pedido que não fez nada não precisa mostrar o cursor só para recolher.
  if (!atual && !(fim && alvos.length === 0)) {
    atual = casa;
    colocar(casa);
    await aparecer(true);
  }
  for (const alvo of alvos) {
    await irAte(alvo);
    clicar(alvo);
    await esperar(PAUSA_APOS_CLIQUE_MS);
  }
  if (alvos.length === 0 || fim) await irAte(casa);
  if (!fim) return;
  await aparecer(false);
  atual = null;
  // Se já há outro passeio na fila, a janela continua.
  if (pendentes === 1) await invoke('recolher_cursor');
}

void listen<Passeio>('passeio', ({ payload }) => {
  pendentes += 1;
  fila = fila
    .then(() => passear(payload))
    .catch((erro) => invoke('registrar_erro', { mensagem: `cursor: ${erro}` }))
    .then(() => void (pendentes -= 1));
});
