import type { PerspectiveCamera } from 'three';
import { ALTURA_CENA_ABERTA, PALCO, type Caixa, type Tamanho } from '../pilula/medidas';

const DISTANCIA_CAMERA = 6;
const PERTO = 0.1;
const LONGE = 40;

/** Onde o tubarão fica e quantos pontos vale uma unidade do mundo. */
export interface Composicao {
  centroX: number;
  centroY: number;
  escala: number;
}

/** Recorte da cena dentro do palco, em pontos, a partir do canto superior esquerdo. */
export interface Quadro {
  x: number;
  y: number;
  largura: number;
  altura: number;
}

/** O tubarão tem 2 unidades de comprimento: escala 66 dá 132 pontos. */
export function composicaoPara(tamanho: Tamanho, caixa: Caixa, faixa: number): Composicao {
  switch (tamanho) {
    case 'pausada':
    case 'repouso':
      return { centroX: 0.5, centroY: caixa.altura * 0.56, escala: 30 };
    case 'atividade':
      return { centroX: 0.745, centroY: faixa + 33, escala: 62 };
    case 'guiando':
      return { centroX: 0.61, centroY: faixa + 33, escala: 62 };
    case 'controle':
      return { centroX: 0.79, centroY: faixa + 112, escala: 92 };
    case 'aberta':
      return { centroX: 0.56, centroY: faixa + 118, escala: 142 };
  }
}

export function quadroDaCena(caixa: Caixa, faixa: number, topo: number): Quadro {
  return {
    x: (PALCO.largura - caixa.largura) / 2,
    y: topo,
    largura: Math.max(1, caixa.largura),
    altura: Math.max(1, Math.min(caixa.altura, faixa + ALTURA_CENA_ABERTA)),
  };
}

/** Metade da largura visível no plano do tubarão, em unidades do mundo. */
export function alcanceVisivel(quadro: Quadro, escala: number): number {
  return quadro.largura / 2 / escala;
}

/** Projeção descentrada: põe a origem do mundo exatamente em `composicao`. */
export function enquadrar(camera: PerspectiveCamera, quadro: Quadro, composicao: Composicao): void {
  const porPonto = PERTO / DISTANCIA_CAMERA / composicao.escala;
  const centroX = composicao.centroX * quadro.largura;
  camera.position.set(0, 0, DISTANCIA_CAMERA);
  camera.projectionMatrix.makePerspective(
    -centroX * porPonto,
    (quadro.largura - centroX) * porPonto,
    composicao.centroY * porPonto,
    -(quadro.altura - composicao.centroY) * porPonto,
    PERTO,
    LONGE,
  );
  camera.projectionMatrixInverse.copy(camera.projectionMatrix).invert();
  camera.updateMatrixWorld();
}
