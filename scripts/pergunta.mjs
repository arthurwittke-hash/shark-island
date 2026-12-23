// Ensaio do Sim/Não: não usa o Gemini nem mexe em nada.
import { lerConexao } from './conexao.mjs';

const conexao = lerConexao();
const resposta = conexao && (await fetch(new URL('/pergunta', conexao.url), { method: 'POST', headers: conexao.cabecalho }).catch(() => null));
if (!resposta?.ok) {
  console.error('Abra o Shark Island e rode de novo.');
  process.exit(1);
}
console.log('Olhe para a pílula: em alguns segundos ela pergunta Sim ou Não.');
