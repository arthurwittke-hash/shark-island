/** Laço de desenho com teto de quadros. Parado, não gasta nada. */

const QUADROS_REPOUSO = 30;
const QUADROS_ATIVIDADE = 60;
/** O navegador não entrega quadros em intervalos exatos. */
const FOLGA_MS = 4;

export type Cadencia = 'parado' | 'repouso' | 'atividade';

export class Ritmo {
  private cadencia: Cadencia = 'parado';
  private pedido = 0;
  private ultimo = 0;

  constructor(private readonly quadro: (agora: number) => void) {}

  mudar(cadencia: Cadencia): void {
    this.cadencia = cadencia;
    if (cadencia === 'parado') {
      cancelAnimationFrame(this.pedido);
      this.pedido = 0;
    } else if (!this.pedido) {
      this.pedido = requestAnimationFrame(this.passo);
    }
  }

  /** Um quadro avulso, para mostrar uma mudança sem ligar o laço. */
  umQuadro(): void {
    if (!this.pedido) requestAnimationFrame((agora) => this.quadro(agora / 1000));
  }

  private readonly passo = (agora: number): void => {
    this.pedido = requestAnimationFrame(this.passo);
    if (agora - this.ultimo < intervalo(this.cadencia) - FOLGA_MS) return;
    this.ultimo = agora;
    this.quadro(agora / 1000);
  };
}

function intervalo(cadencia: Cadencia): number {
  return 1000 / (cadencia === 'repouso' ? QUADROS_REPOUSO : QUADROS_ATIVIDADE);
}
