import { PALCO, type Caixa } from './medidas';

/** Raio das curvas que ligam a pílula à borda da tela, como no notch real. */
const RAIO_OMBRO = 9;
const RAIO_MINIMO = 10;
const RAIO_MAXIMO = 30;
/** Proporção que transforma a altura em raio dos cantos de baixo. */
const RAIO_POR_ALTURA = 0.34;

function raioDeBaixo({ largura, altura }: Caixa): number {
  const desejado = Math.min(RAIO_MAXIMO, Math.max(RAIO_MINIMO, altura * RAIO_POR_ALTURA));
  return Math.min(desejado, altura / 2, largura / 2);
}

/** Contorno que nasce da borda da tela: ombros côncavos em cima, cantos redondos embaixo. */
export function contornoNotch(caixa: Caixa): string {
  const esquerda = (PALCO.largura - caixa.largura) / 2;
  const direita = esquerda + caixa.largura;
  const base = caixa.altura;
  const raio = raioDeBaixo(caixa);
  const ombro = Math.min(RAIO_OMBRO, base / 2);
  return [
    `M${esquerda - ombro} 0`,
    `Q${esquerda} 0 ${esquerda} ${ombro}`,
    `V${base - raio}`,
    curva(esquerda, base - raio, esquerda, base, esquerda + raio, base),
    `H${direita - raio}`,
    curva(direita - raio, base, direita, base, direita, base - raio),
    `V${ombro}`,
    `Q${direita} 0 ${direita + ombro} 0`,
    'Z',
  ].join(' ');
}

/** Contorno solto, para telas sem notch. */
export function contornoFlutuante(caixa: Caixa, topo: number): string {
  const esquerda = (PALCO.largura - caixa.largura) / 2;
  const direita = esquerda + caixa.largura;
  const base = topo + caixa.altura;
  const raio = Math.min(RAIO_MAXIMO, caixa.altura / 2);
  return [
    `M${esquerda + raio} ${topo}`,
    `H${direita - raio}`,
    curva(direita - raio, topo, direita, topo, direita, topo + raio),
    `V${base - raio}`,
    curva(direita, base - raio, direita, base, direita - raio, base),
    `H${esquerda + raio}`,
    curva(esquerda + raio, base, esquerda, base, esquerda, base - raio),
    `V${topo + raio}`,
    curva(esquerda, topo + raio, esquerda, topo, esquerda + raio, topo),
    'Z',
  ].join(' ');
}

/** Canto contínuo: mais macio que um arco de círculo, como nos cantos da Apple. */
function curva(x0: number, y0: number, cx: number, cy: number, x1: number, y1: number): string {
  const TENSAO = 0.62;
  const ponto = (de: number, ate: number) => de + (ate - de) * TENSAO;
  return `C${ponto(x0, cx)} ${ponto(y0, cy)} ${ponto(x1, cx)} ${ponto(y1, cy)} ${x1} ${y1}`;
}
