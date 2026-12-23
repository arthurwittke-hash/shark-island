import type { Novidade } from '../estado/tipos';
import type { Medidas } from '../pilula/medidas';

export interface Desenho {
  ativo: boolean;
  pausado: boolean;
}

export interface Area {
  largura: number;
  altura: number;
  topo: number;
}

/** O que a pílula precisa do mundo de fora: do app nativo ou da prévia no navegador. */
export interface Ponte {
  medidas(): Promise<Medidas | null>;
  desenho(): Promise<Desenho>;
  aoMudarMedidas(acao: (medidas: Medidas) => void): void;
  aoMudarDesenho(acao: (desenho: Desenho) => void): void;
  aoReceber(acao: (novidade: Novidade) => void): void;
  aoMoverMouse(acao: (dentro: boolean) => void): void;
  aoMostrar(acao: () => void): void;
  aoEscrever(acao: () => void): void;
  usarTeclado(usar: boolean): void;
  /** Falha com uma `Recusa` quando o pedido não chega ao Claude. */
  enviarPedido(texto: string): Promise<void>;
  definirArea(area: Area): void;
  registrarErro(mensagem: string): void;
}

export async function criarPonte(): Promise<Ponte> {
  if (import.meta.env.DEV && !('__TAURI_INTERNALS__' in window)) {
    return (await import('./navegador')).ponteDoNavegador();
  }
  return (await import('./nativa')).ponteNativa();
}
