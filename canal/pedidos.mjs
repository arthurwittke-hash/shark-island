// Busca no app os pedidos escritos na pílula, um de cada vez.
import { setTimeout as esperar } from 'node:timers/promises';
import { lerConexao } from '../scripts/conexao.mjs';

const ENTRE_TENTATIVAS_MS = 1000;
const ENTREGUE = 200;
const SEM_NOVIDADE = 204;
const OUTRA_SESSAO_ASSUMIU = 409;

/**
 * Entrega cada pedido a `atender` até outra sessão assumir a pílula.
 * A busca seguinte confirma ao app que o pedido anterior chegou.
 */
export async function acompanharPedidos(atender) {
  let recebido = 0;
  while (true) {
    const resposta = await buscar(recebido);
    if (resposta?.status === OUTRA_SESSAO_ASSUMIU) return;
    if (resposta?.status === ENTREGUE) {
      const pedido = await resposta.json();
      await atender(pedido);
      recebido = pedido.id;
    } else if (resposta?.status !== SEM_NOVIDADE) {
      await esperar(ENTRE_TENTATIVAS_MS);
    }
  }
}

/** Fica esperando até o app ter algo a dizer. Com o app fechado, devolve null. */
async function buscar(recebido) {
  const conexao = lerConexao();
  if (!conexao) return null;
  const destino = new URL(`/pedidos?recebido=${recebido}`, conexao.url);
  return fetch(destino, { headers: conexao.cabecalho }).catch(() => null);
}
