// Abre a interface num navegador de teste e tira prints dos estados e do nado.
// Uso: ./npm run prints [-- filtro]
import { mkdirSync } from 'node:fs';
import { chromium } from 'playwright-core';
import { createServer } from 'vite';

const DESTINO = new URL('../prints/', import.meta.url).pathname;
const TELA = { width: 760, height: 460 };
const ESPERA_MOLA_MS = 600;
const filtro = process.argv[2] ?? '';

const acao = { frase: 'Editando 3 arquivos', icone: 'editar' };
const HISTORICO = [
  { frase: 'Lendo main.ts', icone: 'ler' },
  { frase: 'Procurando no projeto', icone: 'buscar' },
  { frase: 'Rodando os testes', icone: 'rodar' },
  { frase: 'Pesquisando na web', icone: 'web' },
  { ...acao, grupo: 77 },
];

/** Cada cena: o que acontece antes do print e em que instante o relógio congela. */
const CENAS = {
  '1-repouso': { tempo: 6.5 },
  '2-atividade': { eventos: [acao], tempo: 6 },
  '3-aberta': { eventos: HISTORICO, aberta: true, tempo: 6 },
  '4-preciso-de-voce': { eventos: [{ tipo: 'atencao', frase: 'Preciso de você', icone: 'atencao' }], tempo: 9 },
  '5-sem-notch': { url: '?sem-notch', eventos: [acao], tempo: 6 },
  '6-menos-movimento': { eventos: HISTORICO, aberta: true, menosMovimento: true },
  '7-escrevendo': { eventos: HISTORICO, pedido: 'abra o Editor de Texto e escreva oi', tempo: 6 },
  '8-sem-sessao': { eventos: HISTORICO, pedido: 'abra o Editor de Texto e escreva oi', recusa: 'sem-sessao', tempo: 6 },
  'nado-1-calmo': { aberta: true, tempo: 3 },
  'nado-2-trabalhando': { eventos: HISTORICO, aberta: true, tempo: 9.4 },
  'nado-3-chamando': { eventos: [...HISTORICO, { tipo: 'atencao', frase: 'Preciso de você', icone: 'atencao' }], aberta: true, tempo: 12 },
  'nado-4-terminei': { eventos: [...HISTORICO, { tipo: 'fim', frase: 'Terminei', icone: 'pronto' }], aberta: true, tempo: 3.5 },
};

const servidor = await createServer({ server: { port: 1430, strictPort: false }, logLevel: 'error' });
await servidor.listen();
const endereco = servidor.resolvedUrls.local[0];
const navegador = await chromium.launch({ args: ['--use-angle=metal', '--enable-gpu', '--ignore-gpu-blocklist'] });
mkdirSync(DESTINO, { recursive: true });
let falhas = 0;

const escolhidas = Object.entries(CENAS).filter(([nome]) => nome.includes(filtro));
await Promise.all(escolhidas.map(([nome, cena]) => fotografar(nome, cena)));

await navegador.close();
await servidor.close();
console.log(falhas ? `${falhas} erro(s) no console` : `Prints em ${DESTINO}`);
process.exit(falhas ? 1 : 0);

async function fotografar(nome, cena) {
  const pagina = await navegador.newPage({
    viewport: TELA,
    deviceScaleFactor: 2,
    reducedMotion: cena.menosMovimento ? 'reduce' : 'no-preference',
  });
  const reclamar = (texto) => {
    falhas++;
    console.error(`${nome}: ${texto}`);
  };
  pagina.on('console', (m) => m.type() === 'error' && reclamar(m.text()));
  pagina.on('pageerror', (erro) => reclamar(erro.message));
  await pagina.goto(endereco + (cena.url ?? ''));
  await pagina.waitForFunction(() => window.previa?.congelar);
  await pagina.evaluate(({ eventos = [], aberta }) => {
    for (const evento of eventos) window.previa.receber(evento);
    if (aberta) window.previa.mostrar();
  }, cena);
  if (cena.pedido) await escrever(pagina, cena);
  await pagina.waitForTimeout(ESPERA_MOLA_MS);
  if (cena.tempo) await pagina.evaluate((tempo) => window.previa.congelar(tempo), cena.tempo);
  await pagina.screenshot({ path: `${DESTINO}${nome}.png` });
  await pagina.close();
}

async function escrever(pagina, { pedido, recusa }) {
  await pagina.evaluate(() => window.previa.escrever());
  await pagina.keyboard.type(pedido);
  if (!recusa) return;
  await pagina.evaluate((motivo) => window.previa.recusar(motivo), recusa);
  await pagina.keyboard.press('Enter');
}
