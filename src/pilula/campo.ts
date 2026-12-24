import { elemento } from './elemento';

interface Reacoes {
  aoEntrar(): void;
  aoDesistir(): void;
  aoEnviar(texto: string): void;
}

/** Um formulário de um campo só. Enter envia, Esc desiste. */
export class Campo {
  private readonly formulario: HTMLFormElement;
  private readonly texto: HTMLInputElement | HTMLTextAreaElement;

  constructor(id: string, reacoes: Reacoes) {
    this.formulario = elemento<HTMLFormElement>(id);
    this.texto = this.formulario.querySelector<HTMLInputElement | HTMLTextAreaElement>('input, textarea')!;
    // O toque vem antes do foco: a pílula ainda não tem o teclado quando clicam nela.
    for (const chegada of ['pointerdown', 'focus']) this.texto.addEventListener(chegada, () => reacoes.aoEntrar());
    this.formulario.addEventListener('keydown', (evento) => {
      if (evento.key === 'Escape') reacoes.aoDesistir();
      if (evento.key === 'Enter' && evento.target === this.texto) this.enviarComEnter(evento);
    });
    this.formulario.addEventListener('submit', (evento) => {
      evento.preventDefault();
      const texto = this.texto.value.trim();
      if (texto) reacoes.aoEnviar(texto);
    });
  }

  convidar(convite: string): void {
    this.texto.placeholder = convite;
  }

  focar(): void {
    this.texto.focus();
  }

  soltar(): void {
    this.texto.blur();
  }

  /** Só apaga o que já foi enviado, não um texto novo escrito nesse meio-tempo. */
  limpar(enviado = this.texto.value.trim()): void {
    if (this.texto.value.trim() === enviado) this.texto.value = '';
  }

  /** Shift + Enter pula linha. O Enter que confirma um acento ou emoji não envia. */
  private enviarComEnter(evento: KeyboardEvent): void {
    if (evento.shiftKey || evento.isComposing) return;
    evento.preventDefault();
    this.formulario.requestSubmit();
  }
}
