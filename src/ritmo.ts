/** Laço de desenho com teto de quadros. Parado, não gasta nada. */

const QUADROS_POR_SEGUNDO = { repouso: 30, atividade: 60 };
/** O navegador não entrega quadros em intervalos exatos. */
const FOLGA_MS = 4;
/** Um quadro de tela: em repouso, o laço dorme e acorda só para o quadro que vai usar. */
const QUADRO_DE_TELA_MS = 1000 / 60;

export type Cadencia = 'parado' | 'repouso' | 'atividade';

export class Ritmo {
  private cadencia: Cadencia = 'parado';
  private pedido = 0;
  private soneca = 0;
  private ultimo = 0;

  constructor(private readonly quadro: (agora: number) => void) {}

  mudar(cadencia: Cadencia): void {
    if (cadencia === this.cadencia) return;
    this.cadencia = cadencia;
    this.cancelar();
    if (cadencia !== 'parado') this.pedir();
  }

  /** Um quadro avulso, para mostrar uma mudança sem ligar o laço. */
  umQuadro(): void {
    if (this.cadencia === 'parado') requestAnimationFrame((agora) => this.quadro(agora / 1000));
  }

  private pedir(): void {
    this.pedido = requestAnimationFrame(this.passo);
  }

  private cancelar(): void {
    cancelAnimationFrame(this.pedido);
    clearTimeout(this.soneca);
  }

  private readonly passo = (agora: number): void => {
    this.agendarProximo();
    if (this.cadencia === 'parado') return;
    if (agora - this.ultimo < 1000 / QUADROS_POR_SEGUNDO[this.cadencia] - FOLGA_MS) return;
    this.ultimo = agora;
    this.quadro(agora / 1000);
  };

  private agendarProximo(): void {
    if (this.cadencia === 'repouso') {
      const dormir = 1000 / QUADROS_POR_SEGUNDO.repouso - QUADRO_DE_TELA_MS;
      this.soneca = window.setTimeout(() => this.pedir(), dormir);
    } else {
      this.pedir();
    }
  }
}
