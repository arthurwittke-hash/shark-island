import { describe, expect, it } from 'vitest';
import type { Humor } from '../estado/tipos';
import { Comportamento, DURACAO_DA_VOLTA, poseIdeal } from './comportamento';
import { AMPLITUDE_CAUDA, amplitudeEm } from './nado';

const PASSO = 1 / 60;
const ALCANCE = 1.9;

function viver(comportamento: Comportamento, segundos: number, aCada?: () => void): void {
  for (let t = 0; t < segundos; t += PASSO) {
    comportamento.avancar(PASSO, ALCANCE);
    aCada?.();
  }
}

describe('nado', () => {
  it('a onda só cresce, da cabeça até a cauda', () => {
    const amplitudes = Array.from({ length: 11 }, (_, i) => amplitudeEm(i / 10));
    expect(amplitudes).toEqual([...amplitudes].sort((a, b) => a - b));
    expect(amplitudes[0]).toBeLessThan(AMPLITUDE_CAUDA / 10);
  });
});

describe('comportamento', () => {
  it('calmo, às vezes some no azul e volta', () => {
    const fundo: number[] = [];
    const calmo = new Comportamento();
    viver(calmo, 30, () => fundo.push(calmo.corpo.z));
    expect(Math.min(...fundo)).toBeLessThan(-4);
    expect(Math.max(...fundo)).toBeGreaterThan(0);
  });

  it('quando precisa da pessoa, chega perto e olha para ela', () => {
    const tubarao = new Comportamento();
    viver(tubarao, 5);
    tubarao.mudarHumor('chamando');
    viver(tubarao, 5);
    expect(tubarao.corpo.z).toBeGreaterThan(1.5);
    expect(Math.cos(tubarao.corpo.rumo)).toBeGreaterThan(0.6);
  });

  it('ao terminar, dá uma volta completa e volta ao ponto de partida', () => {
    const inicio = poseIdeal('comemorando', 0, ALCANCE);
    const fim = poseIdeal('comemorando', DURACAO_DA_VOLTA, ALCANCE);
    expect(fim.rumo - inicio.rumo).toBeCloseTo(-Math.PI * 2);
    expect(fim.x).toBeCloseTo(inicio.x);
    expect(fim.z).toBeCloseTo(inicio.z);
  });

  it('nunca salta, mesmo mudando de humor o tempo todo', () => {
    const tubarao = new Comportamento();
    const humores: Humor[] = ['trabalhando', 'chamando', 'comemorando', 'calmo', 'chamando', 'trabalhando'];
    let anterior = { ...tubarao.corpo };
    for (const humor of humores) {
      tubarao.mudarHumor(humor);
      viver(tubarao, 1.3, () => {
        const { x, y, z, rumo } = tubarao.corpo;
        expect(Math.hypot(x - anterior.x, y - anterior.y, z - anterior.z)).toBeLessThan(0.15);
        expect(Math.abs(rumo - anterior.rumo)).toBeLessThan(0.25);
        anterior = { ...tubarao.corpo };
      });
    }
  });

  it('com menos movimento, já aparece na pose final e dentro da tela', () => {
    const tubarao = new Comportamento();
    tubarao.mudarHumor('chamando');
    tubarao.saltar(ALCANCE);
    expect(tubarao.corpo.z).toBeGreaterThan(1.5);
    tubarao.mudarHumor('calmo');
    tubarao.saltar(ALCANCE);
    expect(Math.abs(tubarao.corpo.x)).toBeLessThan(ALCANCE);
  });

  it('se curva para dentro da volta', () => {
    const tubarao = new Comportamento();
    tubarao.mudarHumor('comemorando');
    let curvaMaxima = 0;
    viver(tubarao, DURACAO_DA_VOLTA, () => (curvaMaxima = Math.min(curvaMaxima, tubarao.corpo.curva)));
    expect(curvaMaxima).toBeLessThan(-0.4);
  });
});
