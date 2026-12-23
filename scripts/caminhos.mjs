// Onde o app guarda o endereço e o token dele em cada sistema.
import { homedir } from 'node:os';
import { posix, win32 } from 'node:path';

export const NO_WINDOWS = process.platform === 'win32';

const IDENTIFICADOR = 'com.sharkisland.app';
export const NOME_DA_CONEXAO = 'conexao.curl';

/** A partir da pasta da pessoa, no Mac. */
export const CONEXAO_NO_MAC = `Library/Application Support/${IDENTIFICADOR}/${NOME_DA_CONEXAO}`;

export const conexaoNoWindows = (appData) => win32.join(appData, IDENTIFICADOR, NOME_DA_CONEXAO);

export const arquivoDaConexao = () =>
  NO_WINDOWS ? conexaoNoWindows(process.env.APPDATA) : posix.join(homedir(), CONEXAO_NO_MAC);

/** Só um hook do Shark Island cita os dois nomes. */
export const citaConexao = (texto) => texto.includes(IDENTIFICADOR) && texto.includes(NOME_DA_CONEXAO);
