// Regras para acrescentar e retirar os hooks do Shark Island, sem tocar nos outros.

import { win32 } from 'node:path';
import { citaConexao, CONEXAO_NO_MAC, conexaoNoWindows, NO_WINDOWS } from './caminhos.mjs';

/**
 * Lê endereço e token do arquivo privado, então eles nunca aparecem no settings.json
 * nem na lista de processos. Com o app fechado o arquivo não existe e nada acontece.
 */
const NO_MAC = {
  command: [
    `c="$HOME/${CONEXAO_NO_MAC}"`,
    `[ -r "$c" ] && /usr/bin/curl -q -s -m 2 --noproxy '*' -o /dev/null -H 'Content-Type: application/json' --data-binary @- -K "$c" 2>/dev/null`,
    'exit 0',
  ].join('; '),
};

/** No Windows não há shell garantido, então o cmd é chamado direto, com caminhos completos. */
export function hookDoWindows({ SystemRoot, APPDATA }) {
  const sistema = (programa) => win32.join(SystemRoot, 'System32', programa);
  const conexao = conexaoNoWindows(APPDATA);
  const enviar = ['-q', '-s', '-m', '2', '--noproxy', '*', '-o', 'NUL', '-H', 'Content-Type: application/json'];
  return {
    command: sistema('cmd.exe'),
    args: ['/d', '/c', 'if', 'exist', conexao, sistema('curl.exe'), ...enviar, '--data-binary', '@-', '-K', conexao],
  };
}

const EVENTOS = {
  UserPromptSubmit: null,
  PreToolUse: '*',
  PostToolUse: '*',
  PostToolUseFailure: '*',
  PermissionRequest: '*',
  Elicitation: null,
  Notification: 'permission_prompt|elicitation_dialog|elicitation_url_dialog|agent_needs_input',
  Stop: null,
  StopFailure: null,
  Interrupt: null,
  SessionEnd: null,
};

const ehNosso = (hook) =>
  typeof hook?.command === 'string' && citaConexao([hook.command, ...(hook.args ?? [])].join(' '));

export function conectar(ajustes, chamada = NO_WINDOWS ? hookDoWindows(process.env) : NO_MAC) {
  const novo = desconectar(ajustes);
  novo.hooks ??= {};
  for (const [evento, matcher] of Object.entries(EVENTOS)) {
    const grupo = { hooks: [{ type: 'command', ...chamada, async: true, timeout: 5 }] };
    if (matcher) grupo.matcher = matcher;
    novo.hooks[evento] = [...(novo.hooks[evento] ?? []), grupo];
  }
  return novo;
}

export function desconectar(ajustes) {
  const novo = structuredClone(ajustes);
  if (!estaConectado(novo)) return novo;
  for (const [evento, grupos] of Object.entries(novo.hooks)) {
    if (!Array.isArray(grupos) || !grupos.some(temNosso)) continue;
    const restantes = grupos.flatMap(semNossos);
    if (restantes.length > 0) novo.hooks[evento] = restantes;
    else delete novo.hooks[evento];
  }
  if (Object.keys(novo.hooks).length === 0) delete novo.hooks;
  return novo;
}

export function estaConectado(ajustes) {
  return Object.values(ajustes.hooks ?? {}).some((grupos) => Array.isArray(grupos) && grupos.some(temNosso));
}

function temNosso(grupo) {
  return Array.isArray(grupo?.hooks) && grupo.hooks.some(ehNosso);
}

function semNossos(grupo) {
  if (!temNosso(grupo)) return [grupo];
  const hooks = grupo.hooks.filter((hook) => !ehNosso(hook));
  return hooks.length > 0 ? [{ ...grupo, hooks }] : [];
}
