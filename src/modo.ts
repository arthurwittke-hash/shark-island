import type { Modo } from './ponte/ponte';
import { elemento } from './pilula/elemento';

const GUARDADO = 'modo-do-gemini';
const MODOS: readonly unknown[] = ['leve', 'padrao', 'arduo'] satisfies Modo[];

export function modoValido(valor: unknown): Modo {
  return MODOS.includes(valor) ? (valor as Modo) : 'padrao';
}

/** Os três botões Leve, Padrão e Árduo. A escolha fica guardada. */
export function escolhaDeModo(): () => Modo {
  const botoes = [...elemento('modos').querySelectorAll<HTMLButtonElement>('button')];
  let atual = modoValido(localStorage.getItem(GUARDADO));
  const marcar = () => {
    for (const botao of botoes) botao.setAttribute('aria-pressed', String(botao.value === atual));
  };
  for (const botao of botoes) {
    botao.addEventListener('click', () => {
      atual = modoValido(botao.value);
      localStorage.setItem(GUARDADO, atual);
      marcar();
    });
  }
  marcar();
  return () => atual;
}
