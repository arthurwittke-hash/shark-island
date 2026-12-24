import { execFileSync, spawnSync } from 'node:child_process';
import { mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { NO_WINDOWS } from './caminhos.mjs';
import { conectar, desconectar, estaConectado, hookDoWindows } from './hooks.mjs';

const MEUS = {
  model: 'opus',
  hooks: {
    PreToolUse: [{ matcher: 'Bash', hooks: [{ type: 'command', command: 'meu-hook.sh' }] }],
    SessionStart: [{ hooks: [{ type: 'command', command: 'outro.sh' }] }],
  },
};

describe('hooks', () => {
  it('acrescenta sem mexer nos existentes', () => {
    const novo = conectar(MEUS);
    expect(novo.model).toBe('opus');
    expect(novo.hooks.PreToolUse[0]).toEqual(MEUS.hooks.PreToolUse[0]);
    expect(novo.hooks.PreToolUse).toHaveLength(2);
    expect(novo.hooks.SessionStart).toEqual(MEUS.hooks.SessionStart);
  });

  it('desconectar devolve exatamente o que havia antes', () => {
    expect(desconectar(conectar(MEUS))).toEqual(MEUS);
    expect(desconectar(conectar({}))).toEqual({});
  });

  it('conectar duas vezes não duplica', () => {
    expect(conectar(conectar(MEUS))).toEqual(conectar(MEUS));
  });

  it('todos os hooks são assíncronos e sem token à mostra', () => {
    for (const grupos of Object.values(conectar({}).hooks)) {
      for (const hook of grupos.flatMap((grupo) => grupo.hooks)) {
        expect(hook.async).toBe(true);
        expect(hook.command).not.toMatch(/X-Shark-Token/);
      }
    }
  });

  it('no Windows usa caminhos completos e também se desfaz', () => {
    const pc = { SystemRoot: 'C:\\Windows', APPDATA: 'C:\\Users\\Ana Maria\\AppData\\Roaming' };
    const novo = conectar(MEUS, hookDoWindows(pc));
    const [hook] = novo.hooks.Stop[0].hooks;
    expect(hook.command).toBe('C:\\Windows\\System32\\cmd.exe');
    expect(hook.args).toContain('C:\\Windows\\System32\\curl.exe');
    expect(hook.args.at(-1)).toBe('C:\\Users\\Ana Maria\\AppData\\Roaming\\com.sharkisland.app\\conexao.curl');
    expect(conectar(novo, hookDoWindows(pc))).toEqual(novo);
    expect(desconectar(novo)).toEqual(MEUS);
  });

  it('falha em silêncio com o app fechado', () => {
    const nenhuma = join(tmpdir(), 'pasta que nao existe');
    const { SystemRoot } = process.env;
    const chamada = NO_WINDOWS ? hookDoWindows({ SystemRoot, APPDATA: nenhuma }) : undefined;
    const { command, args } = conectar({}, chamada).hooks.Stop[0].hooks[0];
    const [programa, opcoes] = args ? [command, args] : ['/bin/sh', ['-c', command]];
    // O hook pode sair antes de ler a entrada. Para o execFileSync isso seria um erro.
    const fim = spawnSync(programa, opcoes, { input: '{}', env: { ...process.env, HOME: nenhuma } });
    expect([fim.status, `${fim.stdout}${fim.stderr}`]).toEqual([0, '']);
  });
});

describe('scripts', () => {
  let pasta;
  const rodar = (nome) =>
    execFileSync(process.execPath, [fileURLToPath(new URL(nome, import.meta.url))], {
      env: { ...process.env, CLAUDE_CONFIG_DIR: pasta },
      stdio: 'pipe',
    });
  const ler = () => JSON.parse(readFileSync(join(pasta, 'settings.json'), 'utf8'));

  beforeEach(() => {
    pasta = mkdtempSync(join(tmpdir(), 'shark-ajustes-'));
  });
  afterEach(() => rmSync(pasta, { recursive: true }));

  it('faz backup, conecta e desfaz', () => {
    writeFileSync(join(pasta, 'settings.json'), JSON.stringify(MEUS));
    rodar('conectar.mjs');
    expect(estaConectado(ler())).toBe(true);
    const backup = readdirSync(pasta).find((nome) => nome.endsWith('.bak'));
    expect(JSON.parse(readFileSync(join(pasta, backup), 'utf8'))).toEqual(MEUS);
    rodar('desconectar.mjs');
    expect(ler()).toEqual(MEUS);
  });

  it('não toca num arquivo que não entende', () => {
    writeFileSync(join(pasta, 'settings.json'), '{ quebrado');
    expect(() => rodar('conectar.mjs')).toThrow();
    expect(readFileSync(join(pasta, 'settings.json'), 'utf8')).toBe('{ quebrado');
    expect(readdirSync(pasta)).toHaveLength(1);
  });
});
