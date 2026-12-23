// Monta a versão Windows numa pasta pronta para copiar. No Mac, também gera o .zip.
import { execFileSync } from 'node:child_process';
import { cpSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { delimiter, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { NO_WINDOWS } from './caminhos.mjs';

const RAIZ = fileURLToPath(new URL('..', import.meta.url));
/** Fora do Windows, a montagem usa o llvm-mingw de .ferramentas/. */
const ALVO = NO_WINDOWS ? null : 'x86_64-pc-windows-gnullvm';
const COMPILADOR = join(RAIZ, '.ferramentas/llvm-mingw/bin');
const PROGRAMA = join(RAIZ, 'src-tauri/target', ALVO ?? '', 'release');
const DESTINO = join(RAIZ, 'src-tauri/target/windows');
const PASTA = join(DESTINO, 'Shark Island');

const ARQUIVOS = ['LICENSE', 'CREDITOS.md'];
const SCRIPTS = ['ajustes', 'caminhos', 'conectar', 'conexao', 'demo', 'desconectar', 'hooks'];
const ATALHOS = { Conectar: 'conectar', Desconectar: 'desconectar', Demonstracao: 'demo' };

montar();
empacotar();
console.log(`Pronto: ${ALVO ? `${PASTA}.zip` : PASTA}`);

function montar() {
  if (ALVO && !existsSync(COMPILADOR)) {
    console.error('Falta o llvm-mingw em .ferramentas/llvm-mingw. Veja docs/windows.md.');
    process.exit(1);
  }
  const tauri = join(RAIZ, 'node_modules/@tauri-apps/cli/tauri.js');
  const opcoes = ['build', '--no-bundle', ...(ALVO ? ['--target', ALVO] : [])];
  // No fim do PATH, para o compilador do Mac continuar valendo para o próprio Mac.
  const PATH = [process.env.PATH, COMPILADOR].join(delimiter);
  const env = { ...process.env, PATH, CARGO_ENCODED_RUSTFLAGS: semCaminhosPessoais() };
  execFileSync(process.execPath, [tauri, ...opcoes], { cwd: RAIZ, stdio: 'inherit', env });
}

/** Sem isto, o programa levaria dentro dele o nome da pasta e do usuário de quem montou. */
function semCaminhosPessoais() {
  const trocas = { [homedir()]: 'casa', [RAIZ.replace(/[\\/]$/, '')]: 'shark-island' };
  return Object.entries(trocas)
    .map(([de, para]) => `--remap-path-prefix=${de}=${para}`)
    .join('\x1f');
}

function empacotar() {
  rmSync(DESTINO, { recursive: true, force: true });
  mkdirSync(join(PASTA, 'scripts'), { recursive: true });
  cpSync(join(PROGRAMA, 'shark-island.exe'), join(PASTA, 'Shark Island.exe'));
  const carregador = join(PROGRAMA, 'WebView2Loader.dll');
  if (existsSync(carregador)) cpSync(carregador, join(PASTA, 'WebView2Loader.dll'));
  for (const nome of ARQUIVOS) cpSync(join(RAIZ, nome), join(PASTA, nome));
  for (const nome of SCRIPTS) cpSync(join(RAIZ, `scripts/${nome}.mjs`), join(PASTA, `scripts/${nome}.mjs`));
  for (const [nome, script] of Object.entries(ATALHOS)) gravar(`${nome}.cmd`, atalho(script));
  gravar('LEIA-ME.txt', readFileSync(join(RAIZ, 'docs/leia-me-windows.txt'), 'utf8'));
  if (ALVO) execFileSync('/usr/bin/ditto', ['-c', '-k', '--keepParent', '--norsrc', PASTA, `${PASTA}.zip`]);
}

/** Dois cliques rodam o script e deixam o resultado na tela. */
function atalho(script) {
  return `@echo off
where node >nul 2>nul || (echo Falta instalar o Node: https://nodejs.org & pause & exit /b 1)
node "%~dp0scripts\\${script}.mjs"
pause
`;
}

/** O Windows espera o fim de linha dele nos .cmd. */
function gravar(nome, texto) {
  writeFileSync(join(PASTA, nome), texto.replace(/\r?\n/g, '\r\n'));
}
