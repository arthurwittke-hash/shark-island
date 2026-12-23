import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { Ritmo, type Cadencia } from './ritmo';

/** Conta os quadros desenhados num segundo de uma tela de 120 Hz. */
function quadrosEmUmSegundo(cadencia: Cadencia): number {
  let quadros = 0;
  const ritmo = new Ritmo(() => quadros++);
  ritmo.mudar(cadencia);
  vi.advanceTimersByTime(1000);
  ritmo.mudar('parado');
  return quadros;
}

describe('ritmo', () => {
  beforeEach(() => {
    vi.useFakeTimers();
    const tela = 1000 / 120;
    vi.stubGlobal('window', globalThis);
    vi.stubGlobal('requestAnimationFrame', (acao: (agora: number) => void) =>
      setTimeout(() => acao(performance.now()), tela - (performance.now() % tela)),
    );
    vi.stubGlobal('cancelAnimationFrame', clearTimeout);
  });
  afterEach(() => {
    vi.useRealTimers();
    vi.unstubAllGlobals();
  });

  it('respeita os tetos de 30 e 60 quadros', () => {
    expect(quadrosEmUmSegundo('repouso')).toBeLessThanOrEqual(31);
    expect(quadrosEmUmSegundo('repouso')).toBeGreaterThan(20);
    expect(quadrosEmUmSegundo('atividade')).toBeLessThanOrEqual(61);
    expect(quadrosEmUmSegundo('atividade')).toBeGreaterThan(50);
  });

  it('parado, não desenha nem deixa nada agendado', () => {
    expect(quadrosEmUmSegundo('parado')).toBe(0);
    quadrosEmUmSegundo('repouso');
    expect(vi.getTimerCount()).toBe(0);
  });

  it('parar no meio de um quadro encerra o laço', () => {
    const ritmo: Ritmo = new Ritmo(() => ritmo.mudar('parado'));
    ritmo.mudar('atividade');
    vi.advanceTimersByTime(100);
    expect(vi.getTimerCount()).toBe(0);
  });
});
