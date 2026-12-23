export interface Ponto {
  x: number;
  y: number;
}

const DURACAO_MINIMA_MS = 250;
const DURACAO_MAXIMA_MS = 450;
const MS_POR_PONTO = 0.25;
/** Menor que 1: a mola passa um nada do alvo e volta. */
const AMORTECIMENTO = 0.82;
/** Quantas constantes de tempo até a mola parar a menos de 1% do alvo. */
const ASSENTAMENTO = 5;
const CURVA = 0.14;
const CURVA_MAXIMA = 90;

export function duracao(de: Ponto, para: Ponto): number {
  const distancia = Math.hypot(para.x - de.x, para.y - de.y);
  return Math.min(DURACAO_MINIMA_MS + distancia * MS_POR_PONTO, DURACAO_MAXIMA_MS);
}

/** De 0 a 1 como uma mola solta: arranca rápido e assenta devagar. */
export function mola(fracao: number): number {
  if (fracao <= 0) return 0;
  if (fracao >= 1) return 1;
  const frequencia = ASSENTAMENTO / AMORTECIMENTO;
  const amortecida = frequencia * Math.sqrt(1 - AMORTECIMENTO ** 2);
  const seno = ((AMORTECIMENTO * frequencia) / amortecida) * Math.sin(amortecida * fracao);
  return 1 - Math.exp(-AMORTECIMENTO * frequencia * fracao) * (Math.cos(amortecida * fracao) + seno);
}

/** Onde está o cursor `tempo` milissegundos depois de sair, num arco leve. */
export function posicao(de: Ponto, para: Ponto, tempo: number): Ponto {
  const dx = para.x - de.x;
  const dy = para.y - de.y;
  const distancia = Math.hypot(dx, dy);
  if (distancia === 0) return para;
  const desvio = Math.min(distancia * CURVA, CURVA_MAXIMA) / distancia;
  const meio = { x: de.x + dx / 2 + dy * desvio, y: de.y + dy / 2 - dx * desvio };
  const p = mola(tempo / duracao(de, para));
  const eixo = (a: number, b: number, c: number) => (1 - p) ** 2 * a + 2 * (1 - p) * p * b + p ** 2 * c;
  return { x: eixo(de.x, meio.x, para.x), y: eixo(de.y, meio.y, para.y) };
}
