// Lê e grava o settings.json do Claude Code com backup e troca atômica.
import { copyFileSync, existsSync, mkdirSync, readFileSync, realpathSync, renameSync, statSync, writeFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { dirname, join } from 'node:path';

const PASTA = process.env.CLAUDE_CONFIG_DIR ?? join(homedir(), '.claude');
const MODO_PRIVADO = 0o600;

export function lerAjustes() {
  const caminho = join(PASTA, 'settings.json');
  if (!existsSync(caminho)) return { caminho, existe: false, ajustes: {} };
  const real = realpathSync(caminho);
  const texto = readFileSync(real, 'utf8');
  try {
    const ajustes = texto.trim() ? JSON.parse(texto) : {};
    if (typeof ajustes !== 'object' || ajustes === null || Array.isArray(ajustes)) throw new Error();
    return { caminho: real, existe: true, ajustes };
  } catch {
    console.error(`Não consegui entender ${real}. Não mudei nada. Confira se o JSON está válido.`);
    process.exit(1);
  }
}

/** Devolve o caminho do backup, ou null se ainda não havia arquivo. */
export function gravarAjustes({ caminho, existe }, ajustes) {
  mkdirSync(dirname(caminho), { recursive: true });
  const modo = existe ? statSync(caminho).mode & 0o777 : MODO_PRIVADO;
  let backup = null;
  if (existe) {
    const momento = new Date().toISOString().replace(/[:.]/g, '-');
    backup = `${caminho}.shark-island-${momento}.bak`;
    copyFileSync(caminho, backup);
  }
  const provisorio = `${caminho}.shark-island.tmp`;
  writeFileSync(provisorio, `${JSON.stringify(ajustes, null, 2)}\n`, { mode: modo });
  renameSync(provisorio, caminho);
  return backup;
}
