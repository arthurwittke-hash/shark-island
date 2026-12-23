import { MAXIMO_HISTORICO } from '../estado/estado';
import { describe, expect, it } from 'vitest';
import { caixaPara, faixaDaCamera, PALCO, type Medidas } from './medidas';
import { contornoFlutuante, contornoNotch } from './forma';
import { haQuantoTempo } from './tempo';

const notch: Medidas = { temNotch: true, larguraNotch: 185, alturaNotch: 32, margemTopo: 0 };
const semNotch: Medidas = { temNotch: false, larguraNotch: 0, alturaNotch: 0, margemTopo: 30 };

describe('medidas', () => {
  it('sempre sobra pílula dos dois lados da câmera', () => {
    for (const tamanho of ['repouso', 'atividade', 'aberta'] as const) {
      expect(caixaPara(tamanho, notch).largura).toBeGreaterThan(notch.larguraNotch + 80);
    }
  });

  it('o texto da atividade cabe abaixo da câmera', () => {
    expect(caixaPara('atividade', notch).altura - faixaDaCamera(notch)).toBeGreaterThanOrEqual(56);
  });

  it('nunca passa da janela', () => {
    for (const medidas of [notch, semNotch]) {
      const caixa = caixaPara('aberta', medidas, MAXIMO_HISTORICO);
      expect(caixa.altura + medidas.margemTopo).toBeLessThanOrEqual(PALCO.altura);
      expect(caixa.largura).toBeLessThan(PALCO.largura);
    }
  });
});

describe('contorno', () => {
  it('gera números válidos mesmo com a pílula fechada', () => {
    const vazia = { largura: 0, altura: 0 };
    expect(contornoNotch(vazia)).not.toContain('NaN');
    expect(contornoFlutuante(vazia, 30)).not.toContain('NaN');
  });
});

describe('haQuantoTempo', () => {
  it('fala como gente', () => {
    expect(haQuantoTempo(0, 3_000)).toBe('agora');
    expect(haQuantoTempo(0, 42_000)).toBe('há 42 s');
    expect(haQuantoTempo(0, 150_000)).toBe('há 2 min');
    expect(haQuantoTempo(0, 7_300_000)).toBe('há 2 h');
  });
});
