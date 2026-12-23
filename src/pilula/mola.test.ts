import { describe, expect, it } from 'vitest';
import { DURACAO_MAXIMA, Mola } from './mola';

describe('Mola', () => {
  it('chega ao destino em até 350 ms, sem salto visível no fim', () => {
    const mola = new Mola(34);
    mola.ir(388, 0);
    const quaseNoFim = mola.valor(DURACAO_MAXIMA - 0.001);
    expect(Math.abs(quaseNoFim - 388)).toBeLessThan(0.6);
    expect(mola.valor(DURACAO_MAXIMA)).toBe(388);
  });

  it('passa um pouco do ponto, como gelatina firme', () => {
    const mola = new Mola(0);
    mola.ir(100, 0);
    const maximo = Math.max(...Array.from({ length: 350 }, (_, ms) => mola.valor(ms / 1000)));
    expect(maximo).toBeGreaterThan(101);
    expect(maximo).toBeLessThan(108);
  });

  it('muda de ideia no meio do caminho sem dar tranco', () => {
    const mola = new Mola(0);
    mola.ir(100, 0);
    const antes = mola.valor(0.06);
    mola.ir(20, 0.06);
    expect(mola.valor(0.06)).toBeCloseTo(antes, 6);
    expect(mola.valor(0.061)).toBeGreaterThan(antes);
  });
});
