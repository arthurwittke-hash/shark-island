// Canal do Claude Code: leva os pedidos da pílula para a sessão aberta no Terminal.
// Quem inicia este arquivo é o próprio Claude Code, por sessao/.mcp.json.
import { Server } from '@modelcontextprotocol/sdk/server/index.js';
import { StdioServerTransport } from '@modelcontextprotocol/sdk/server/stdio.js';
import { acompanharPedidos } from './pedidos.mjs';

const INSTRUCOES =
  'Cada <channel source="shark-island"> traz um pedido que a pessoa escreveu na pílula do Mac dela. ' +
  'Atenda como se ela tivesse escrito aqui. Siga as regras do CLAUDE.md desta pasta.';

const canal = new Server(
  { name: 'shark-island', version: '0.1.0' },
  { capabilities: { experimental: { 'claude/channel': {} } }, instructions: INSTRUCOES },
);

// Sem isto, um canal órfão continuaria pegando pedidos depois de a sessão fechar.
process.stdin.on('close', () => process.exit(0));

// Fora do `npm run sessao` o Claude Code descartaria os pedidos em silêncio.
canal.oninitialized = () => {
  if (process.env.SHARK_CANAL === '1') void acompanharPedidos(entregar);
};

await canal.connect(new StdioServerTransport());

function entregar({ id, texto }) {
  return canal.notification({
    method: 'notifications/claude/channel',
    params: { content: texto, meta: { pedido: String(id) } },
  });
}
