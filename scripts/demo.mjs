// Mostra todos os estados em sequência, enviando eventos de mentira ao app aberto.
import { execFileSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { setTimeout as esperar } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';
import { NO_WINDOWS } from './caminhos.mjs';
import { lerConexao } from './conexao.mjs';

const APP = fileURLToPath(new URL('../src-tauri/target/release/bundle/macos/Shark Island.app', import.meta.url));
const TENTATIVAS = 20;
const ENTRE_TENTATIVAS_MS = 250;

const ferramenta = (tool_name, tool_input = {}) => ({ hook_event_name: 'PreToolUse', tool_name, tool_input });
const evento = (hook_event_name) => ({ hook_event_name });

/** Faz o papel do clique, que abre a pílula. */
const ABRIR = null;

const ROTEIRO = [
  [evento('UserPromptSubmit'), 2500],
  [ferramenta('Read', { file_path: '/demo/src/main.ts' }), 2500],
  [ferramenta('Grep'), 2000],
  [ferramenta('Edit', { file_path: '/demo/src/agua.ts' }), 1200],
  [ferramenta('Edit', { file_path: '/demo/src/luz.ts' }), 1200],
  [ferramenta('Edit', { file_path: '/demo/src/nado.ts' }), 2500],
  [ferramenta('Bash', { command: 'npm test' }), 3500],
  [evento('PermissionRequest'), 6000],
  [evento('PostToolUse'), 500],
  [ferramenta('WebSearch'), 2500],
  [ABRIR, 5000],
  [evento('Stop'), 9000],
];

const { url, cabecalho } = await conectarAoApp();
for (const [passo, pausa] of ROTEIRO) {
  console.log(passo?.tool_name ?? passo?.hook_event_name ?? 'Pílula aberta');
  await enviar(passo);
  await esperar(pausa);
}
console.log('Fim. A pílula volta ao repouso. Clique nela para ver as últimas ações.');

async function enviar(passo) {
  const corpo = JSON.stringify({ session_id: 'demo', cwd: '/demo/shark-island', ...passo });
  const destino = passo === ABRIR ? new URL('/abrir', url) : url;
  const { ok, status } = await fetch(destino, { method: 'POST', headers: cabecalho, body: corpo });
  if (!ok) throw new Error(`O app recusou o evento (${status}).`);
}

async function conectarAoApp() {
  const aberto = lerConexao();
  if (!aberto || !(await responde(aberto.url))) {
    abrirApp();
  }
  for (let vez = 0; vez < TENTATIVAS; vez++) {
    const conexao = lerConexao();
    if (conexao && (await responde(conexao.url))) return conexao;
    await esperar(ENTRE_TENTATIVAS_MS);
  }
  console.error('Não encontrei o Shark Island aberto. Abra o app e tente de novo.');
  process.exit(1);
}

function abrirApp() {
  const falta = NO_WINDOWS
    ? 'Abra o Shark Island e rode de novo.'
    : !existsSync(APP) && 'O app ainda não foi montado. Rode antes: ./npm run app';
  if (falta) {
    console.error(falta);
    process.exit(1);
  }
  execFileSync('open', [APP]);
}

function responde(url) {
  return fetch(url).then(
    () => true,
    () => false,
  );
}
