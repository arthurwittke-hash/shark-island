import type { Humor } from '../estado/tipos';

/** Onde o tubarão está e para onde aponta. Ângulo 0 olha para a câmera; -π/2, para a esquerda. */
export interface Pose {
  x: number;
  y: number;
  z: number;
  rumo: number;
  inclinacao: number;
  /** Batidas da cauda, em radianos por segundo. */
  ritmo: number;
  forca: number;
}

export interface Corpo extends Pose {
  /** Curvatura do corpo: o corpo se dobra para dentro da volta. */
  curva: number;
  rolagem: number;
  fase: number;
}

const ESQUERDA = -Math.PI / 2;
const VOLTA_COMPLETA = Math.PI * 2;

const PERIODO_PASSEIO = 24;
const RAIO_PASSEIO = { minimo: 0.9, maximo: 4.3, porAlcance: 0.8 };
/** Na faixa estreita do repouso ele se afasta menos, para continuar visível ao lado da câmera. */
const FUNDURA_PASSEIO = { maxima: 2.7, vezesAlcance: 6.5 };
export const DURACAO_DA_VOLTA = 4.4;
const RAIO_DA_VOLTA = 0.8;
/** No fundo da volta ele chega mais perto, para não perder a luz. */
const APROXIMAR_NA_VOLTA = 0.75;

/** Rapidez com que uma pose vira a outra. */
const RAPIDEZ_POSICAO = 1.9;
const RAPIDEZ_RUMO = 5;
const RAPIDEZ_CURVA = 4;
const CURVA_POR_GIRO = 0.45;
const CURVA_MAXIMA = 0.8;
const ROLAGEM_POR_CURVA = 0.75;
/** Quanto o deslocamento puxa o focinho: ele nada para onde vai, não desliza de lado. */
const PESO_DO_MOVIMENTO = 0.9;

/** A pose ideal de cada humor, `t` segundos depois de começar. */
export function poseIdeal(humor: Humor, t: number, alcance: number): Pose {
  switch (humor) {
    case 'calmo':
      return passeio(t, alcance);
    case 'trabalhando':
      return cruzeiro(t);
    case 'chamando':
      return aproximacao(t);
    case 'comemorando':
      return voltaElegante(t);
  }
}

/** Volta larga: passa perto, vai embora e some no azul. */
function passeio(t: number, alcance: number): Pose {
  const { minimo, maximo, porAlcance } = RAIO_PASSEIO;
  const raio = Math.min(maximo, Math.max(minimo, alcance * porAlcance));
  const fundura = Math.min(FUNDURA_PASSEIO.maxima, FUNDURA_PASSEIO.vezesAlcance / alcance);
  const angulo = (t / PERIODO_PASSEIO) * VOLTA_COMPLETA - 0.9;
  return {
    x: -raio * Math.sin(angulo),
    y: 0.05 * Math.sin(t * 0.4),
    z: 0.3 - fundura + fundura * Math.cos(angulo),
    rumo: Math.atan2(-raio * Math.cos(angulo), -fundura * Math.sin(angulo)),
    inclinacao: 0.04 * Math.sin(t * 0.4 + 1),
    ritmo: 3.4,
    forca: 0.75,
  };
}

/** Nado firme contra a corrente, com pequenas correções de rumo. */
function cruzeiro(t: number): Pose {
  return {
    x: 0.1 * Math.sin(t * 0.5),
    y: 0.035 * Math.sin(t * 0.83),
    z: 0.1 + 0.18 * Math.sin(t * 0.37),
    rumo: ESQUERDA + 0.34 + 0.2 * Math.sin(t * 0.62),
    inclinacao: 0.03 * Math.sin(t * 0.7),
    ritmo: 7,
    forca: 1,
  };
}

/** Chega perto, quase de frente, e fica olhando. */
function aproximacao(t: number): Pose {
  return {
    x: 0.12 + 0.04 * Math.sin(t * 0.6),
    y: 0.03 * Math.sin(t * 0.9),
    z: 1.75 + 0.1 * Math.sin(t * 0.5),
    rumo: -0.5 + 0.12 * Math.sin(t * 0.45),
    inclinacao: 0.02,
    ritmo: 2.8,
    forca: 0.6,
  };
}

/** Um círculo completo e inclinado; depois segue planando. */
function voltaElegante(t: number): Pose {
  const base = cruzeiro(0);
  const giro = VOLTA_COMPLETA * suave(Math.min(1, t / DURACAO_DA_VOLTA));
  const rumo = base.rumo - giro;
  const lado = (angulo: number) => ({ x: Math.cos(angulo), z: -Math.sin(angulo) });
  const partida = lado(base.rumo);
  const atual = lado(rumo);
  return {
    x: base.x + RAIO_DA_VOLTA * (atual.x - partida.x),
    y: 0.14 * Math.sin(giro / 2),
    z: base.z + RAIO_DA_VOLTA * (atual.z - partida.z) + APROXIMAR_NA_VOLTA * Math.sin(giro / 2),
    rumo,
    inclinacao: -0.12 * Math.sin(giro),
    ritmo: 5.5,
    forca: 0.95,
  };
}

function suave(x: number): number {
  return x * x * (3 - 2 * x);
}

function menorAngulo(angulo: number): number {
  return Math.atan2(Math.sin(angulo), Math.cos(angulo));
}

const EIXOS = ['x', 'y', 'z'] as const;
type Trio = [number, number, number];

/** Vive a pose do humor atual e passa de um humor a outro sem tranco. */
export class Comportamento {
  readonly corpo: Corpo;
  private humor: Humor = 'calmo';
  private t = 0;
  private alcance = 1;
  private velocidade: Trio = [0, 0, 0];
  /** Diferença entre onde ele está e onde o novo humor queria que estivesse. */
  private sobra: Trio = [0, 0, 0];
  private sobraVelocidade: Trio = [0, 0, 0];

  constructor() {
    this.corpo = { ...poseIdeal('calmo', 0, this.alcance), curva: 0, rolagem: 0, fase: 0 };
  }

  mudarHumor(humor: Humor): void {
    if (humor === this.humor) return;
    this.humor = humor;
    this.t = 0;
    const inicio = poseIdeal(humor, 0, this.alcance);
    this.sobra = EIXOS.map((eixo) => this.corpo[eixo] - inicio[eixo]) as Trio;
    this.sobraVelocidade = [...this.velocidade];
  }

  /** Vai direto à pose final, para quem pediu menos movimento. */
  saltar(alcance: number): void {
    this.alcance = alcance;
    this.sobra = [0, 0, 0];
    this.sobraVelocidade = [0, 0, 0];
    Object.assign(this.corpo, poseIdeal(this.humor, this.t, this.alcance), { curva: 0, rolagem: 0 });
  }

  avancar(passo: number, alcance: number): void {
    if (passo <= 0) return;
    this.t += passo;
    this.alcance = alcance;
    const ideal = poseIdeal(this.humor, this.t, alcance);
    this.mover(ideal, passo);
    this.apontar(ideal, passo);
    const { corpo } = this;
    const aproximar = 1 - Math.exp(-passo * RAPIDEZ_POSICAO);
    corpo.ritmo += (ideal.ritmo - corpo.ritmo) * aproximar;
    corpo.forca += (ideal.forca - corpo.forca) * aproximar;
    corpo.inclinacao += (ideal.inclinacao - corpo.inclinacao) * aproximar;
    corpo.fase += corpo.ritmo * passo;
  }

  private mover(ideal: Pose, passo: number): void {
    const k = RAPIDEZ_POSICAO;
    const envelope = Math.exp(-k * passo);
    EIXOS.forEach((eixo, i) => {
      const impulso = this.sobraVelocidade[i] + k * this.sobra[i];
      this.sobra[i] = (this.sobra[i] + impulso * passo) * envelope;
      this.sobraVelocidade[i] = (this.sobraVelocidade[i] - k * impulso * passo) * envelope;
      const novo = ideal[eixo] + this.sobra[i];
      this.velocidade[i] = (novo - this.corpo[eixo]) / passo;
      this.corpo[eixo] = novo;
    });
  }

  private apontar(ideal: Pose, passo: number): void {
    const { corpo, velocidade } = this;
    const alvo = Math.atan2(
      Math.sin(ideal.rumo) + velocidade[0] * PESO_DO_MOVIMENTO,
      Math.cos(ideal.rumo) + velocidade[2] * PESO_DO_MOVIMENTO,
    );
    const giro = menorAngulo(alvo - corpo.rumo) * (1 - Math.exp(-passo * RAPIDEZ_RUMO));
    corpo.rumo += giro;
    const desejada = Math.max(-CURVA_MAXIMA, Math.min(CURVA_MAXIMA, (giro / passo) * CURVA_POR_GIRO));
    corpo.curva += (desejada - corpo.curva) * (1 - Math.exp(-passo * RAPIDEZ_CURVA));
    corpo.rolagem = -corpo.curva * ROLAGEM_POR_CURVA;
  }
}
