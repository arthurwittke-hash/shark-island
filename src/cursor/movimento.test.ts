import { describe, expect, it } from 'vitest';
import { duracao, mola, posicao } from './movimento';

const DE = { x: 100, y: 100 };
const PARA = { x: 700, y: 100 };

describe('movimento do cursor', () => {
  it('dura de 250 a 450 ms conforme a distância', () => {
    expect(duracao(DE, DE)).toBe(250);
    expect(duracao(DE, { x: 500, y: 100 })).toBe(350);
    expect(duracao(DE, { x: 3000, y: 2000 })).toBe(450);
  });

  it('sai do começo e para exatamente no alvo', () => {
    expect(posicao(DE, PARA, 0)).toEqual(DE);
    expect(posicao(DE, PARA, duracao(DE, PARA))).toEqual(PARA);
  });

  it('faz uma curva e não anda em velocidade constante', () => {
    expect(posicao(DE, PARA, 100).y).toBeLessThan(DE.y);
    expect(mola(0.25)).toBeGreaterThan(0.4);
  });

  it('quase não passa do alvo', () => {
    const maior = Math.max(...Array.from({ length: 101 }, (_, i) => mola(i / 100)));
    expect(maior).toBeGreaterThan(1);
    expect(maior).toBeLessThan(1.03);
  });
});
