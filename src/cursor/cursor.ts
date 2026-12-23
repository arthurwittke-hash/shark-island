import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { elemento } from '../pilula/elemento';
import { duracao, posicao, type Ponto } from './movimento';
import './cursor.css';

/** Um passeio: sai de perto da pílula, clica em cada alvo e volta. */
export interface Passeio {
  casa: Ponto;
  alvos: Ponto[];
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

/** Um passeio novo abandona o anterior. */
let vez = 0;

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
    const minhaVez = vez;
    const quadro = (agora: number) => {
      inicio ??= agora;
      const tempo = agora - inicio;
      if (minhaVez !== vez) return pronto();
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

async function passear({ casa, alvos }: Passeio): Promise<void> {
  const minhaVez = ++vez;
  colocar(casa);
  await aparecer(true);
  let atual = casa;
  for (const alvo of [...alvos, casa]) {
    if (minhaVez !== vez) return;
    await ir(atual, alvo);
    atual = alvo;
    if (alvo === casa) break;
    clicar(alvo);
    await esperar(PAUSA_APOS_CLIQUE_MS);
  }
  if (minhaVez !== vez) return;
  await aparecer(false);
  if (minhaVez === vez) await invoke('recolher_cursor');
}

void listen<Passeio>('passeio', ({ payload }) => void passear(payload));
