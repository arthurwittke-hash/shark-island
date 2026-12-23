/** Mola subamortecida com solução exata: não acumula erro nem treme. */

/** Tempo máximo de qualquer mudança de forma. */
export const DURACAO_MAXIMA = 0.35;

const AMORTECIMENTO = 0.74;
const FREQUENCIA = 27;
const FREQUENCIA_AMORTECIDA = FREQUENCIA * Math.sqrt(1 - AMORTECIMENTO ** 2);

export class Mola {
  private origem: number;
  private alvo: number;
  private velocidadeInicial = 0;
  private inicio = 0;

  constructor(valor: number) {
    this.origem = valor;
    this.alvo = valor;
  }

  /** Muda o destino sem perder a velocidade atual. Tempos em segundos. */
  ir(alvo: number, agora: number): void {
    if (alvo === this.alvo) return;
    const { valor, velocidade } = this.estado(agora);
    this.origem = valor;
    this.velocidadeInicial = velocidade;
    this.alvo = alvo;
    this.inicio = agora;
  }

  saltar(alvo: number): void {
    this.origem = alvo;
    this.alvo = alvo;
    this.velocidadeInicial = 0;
  }

  valor(agora: number): number {
    return this.estado(agora).valor;
  }

  parada(agora: number): boolean {
    return this.origem === this.alvo || agora - this.inicio >= DURACAO_MAXIMA;
  }

  private estado(agora: number): { valor: number; velocidade: number } {
    if (this.parada(agora)) return { valor: this.alvo, velocidade: 0 };
    const t = Math.max(0, agora - this.inicio);
    const desvio = this.origem - this.alvo;
    const queda = AMORTECIMENTO * FREQUENCIA;
    const seno = (this.velocidadeInicial + queda * desvio) / FREQUENCIA_AMORTECIDA;
    const envelope = Math.exp(-queda * t);
    const c = Math.cos(FREQUENCIA_AMORTECIDA * t);
    const s = Math.sin(FREQUENCIA_AMORTECIDA * t);
    const oscilacao = desvio * c + seno * s;
    const derivada = FREQUENCIA_AMORTECIDA * (seno * c - desvio * s);
    return {
      valor: this.alvo + envelope * oscilacao,
      velocidade: envelope * (derivada - queda * oscilacao),
    };
  }
}
