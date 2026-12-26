// Preenche o formulário de teste no Safari ou no Edge, sem usar o Gemini e sem enviar.
import { lerConexao } from './conexao.mjs';

const conexao = lerConexao();
const resposta = conexao && (await fetch(new URL('/preencher', conexao.url), { method: 'POST', headers: conexao.cabecalho }).catch(() => null));
if (!resposta?.ok) {
  console.error('Abra o Shark Island e rode de novo.');
  process.exit(1);
}
console.log('O navegador vai abrir o formulário de teste e o tubarão preenche os campos. Nada é enviado.');
