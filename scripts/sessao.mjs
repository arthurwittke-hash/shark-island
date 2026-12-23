// Abre no Terminal a sessão do Claude Code que atende a pílula.
import { spawn } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const PASTA = fileURLToPath(new URL('../sessao', import.meta.url));
const OPCOES = [
  ['--dangerously-load-development-channels', 'server:shark-island'],
  ['--settings', 'ajustes.json'],
  ['--permission-mode', 'manual'],
].flat();

const sessao = spawn('claude', OPCOES, {
  cwd: PASTA,
  stdio: 'inherit',
  env: { ...process.env, SHARK_CANAL: '1' },
});
sessao.on('error', () => {
  console.error('Não encontrei o Claude Code. Confira se o comando "claude" abre no Terminal.');
  process.exit(1);
});
sessao.on('exit', (codigo) => process.exit(codigo ?? 0));
