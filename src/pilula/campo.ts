import { elemento } from './elemento';

interface Reacoes {
  aoEntrar(): void;
  aoSair(): void;
  aoDesistir(): void;
  aoEnviar(texto: string): void;
}

/** O campo onde a pessoa escreve o pedido. */
export class Campo {
  private readonly formulario = elemento<HTMLFormElement>('pedido');
  private readonly texto = elemento<HTMLInputElement>('texto');
  private enviando = false;

  constructor(reacoes: Reacoes) {
    this.texto.addEventListener('focus', () => reacoes.aoEntrar());
    window.addEventListener('blur', () => reacoes.aoSair());
    this.formulario.addEventListener('keydown', (evento) => {
      if (evento.key === 'Escape') reacoes.aoDesistir();
    });
    this.formulario.addEventListener('submit', (evento) => {
      evento.preventDefault();
      const texto = this.texto.value.trim();
      if (texto && !this.enviando) reacoes.aoEnviar(texto);
    });
  }

  contem(alvo: EventTarget | null): boolean {
    return alvo instanceof Node && this.formulario.contains(alvo);
  }

  focar(): void {
    this.texto.focus();
  }

  soltar(): void {
    this.texto.blur();
  }

  limpar(): void {
    this.texto.value = '';
  }

  /** O texto continua no campo até sabermos que o pedido chegou. */
  marcarEnvio(enviando: boolean): void {
    this.enviando = enviando;
    this.formulario.toggleAttribute('data-enviando', enviando);
  }
}
