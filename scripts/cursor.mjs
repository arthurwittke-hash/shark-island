// Demonstração do cursor do tubarão: três pontos, três cliques, sem tocar em nada.
import { lerConexao } from './conexao.mjs';

const conexao = lerConexao();
const resposta = conexao && (await fetch(new URL('/cursor', conexao.url), { method: 'POST', headers: conexao.cabecalho }).catch(() => null));
if (!resposta?.ok) {
  console.error('Abra o Shark Island e rode de novo.');
  process.exit(1);
}
console.log('Olhe para a tela: o cursor sai de perto da pílula, clica em três pontos e volta.');
