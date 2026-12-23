// Lê o endereço e o token que o app aberto grava fora do repositório.
import { existsSync, readFileSync } from 'node:fs';
import { arquivoDaConexao } from './caminhos.mjs';

const ARQUIVO = arquivoDaConexao();

/** Devolve null com o app fechado. */
export function lerConexao() {
  if (!existsSync(ARQUIVO)) return null;
  const texto = readFileSync(ARQUIVO, 'utf8');
  const valor = (campo) => texto.match(new RegExp(`^${campo} = "(.+)"$`, 'm'))?.[1];
  const [nome, token] = valor('header')?.split(': ') ?? [];
  return token ? { url: valor('url'), cabecalho: { [nome]: token } } : null;
}
