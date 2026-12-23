import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { setTimeout as esperar } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';
import { Client } from '@modelcontextprotocol/sdk/client/index.js';
import { StdioClientTransport } from '@modelcontextprotocol/sdk/client/stdio.js';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';

const CANAL = fileURLToPath(new URL('./canal.mjs', import.meta.url));
const TOKEN = 'token-de-teste';

let casa;
let app;
let buscas;
let pedidos;
let claude;

/** Faz o papel do app: entrega os pedidos da lista e depois segura a conexão. */
beforeEach(async () => {
  casa = mkdtempSync(join(tmpdir(), 'shark-canal-'));
  buscas = [];
  pedidos = [];
  app = createServer((busca, resposta) => {
    buscas.push({ endereco: busca.url, token: busca.headers['x-shark-token'] });
    const pedido = pedidos.shift();
    if (pedido) resposta.end(JSON.stringify(pedido));
  });
  await new Promise((pronto) => app.listen(0, '127.0.0.1', pronto));
  const pasta = join(casa, 'Library/Application Support/com.sharkisland.app');
  mkdirSync(pasta, { recursive: true });
  const url = `http://127.0.0.1:${app.address().port}/evento`;
  writeFileSync(join(pasta, 'conexao.curl'), `url = "${url}"\nheader = "X-Shark-Token: ${TOKEN}"\n`);
});

afterEach(async () => {
  await claude?.close();
  app.closeAllConnections();
  app.close();
  rmSync(casa, { recursive: true });
});

/** Faz o papel do Claude Code: inicia o canal e anota o que ele empurra. */
async function abrirSessao(ambiente) {
  const mensagens = [];
  claude = new Client({ name: 'claude-de-teste', version: '1' });
  claude.fallbackNotificationHandler = async (mensagem) => void mensagens.push(mensagem);
  const transporte = new StdioClientTransport({
    command: process.execPath,
    args: [CANAL],
    env: { HOME: casa, ...ambiente },
  });
  await claude.connect(transporte);
  return { mensagens, processo: transporte.pid };
}

it('leva o pedido à sessão e confirma ao app', async () => {
  pedidos.push({ id: 7, texto: 'abra o Editor de Texto e escreva "oi"' });
  const { mensagens } = await abrirSessao({ SHARK_CANAL: '1' });

  await vi.waitFor(() => expect(buscas).toHaveLength(2));
  expect(claude.getServerCapabilities().experimental).toEqual({ 'claude/channel': {} });
  expect(mensagens).toMatchObject([
    {
      method: 'notifications/claude/channel',
      params: { content: 'abra o Editor de Texto e escreva "oi"', meta: { pedido: '7' } },
    },
  ]);
  expect(buscas).toEqual([
    { endereco: '/pedidos?recebido=0', token: TOKEN },
    { endereco: '/pedidos?recebido=7', token: TOKEN },
  ]);
});

it('não pega pedidos numa sessão aberta sem o canal ligado', async () => {
  await abrirSessao({});
  await esperar(300);
  expect(buscas).toEqual([]);
});

it('termina junto com a sessão, sem deixar um canal órfão', async () => {
  const { processo } = await abrirSessao({ SHARK_CANAL: '1' });
  await claude.close();
  await vi.waitFor(() => expect(() => process.kill(processo, 0)).toThrow());
});
