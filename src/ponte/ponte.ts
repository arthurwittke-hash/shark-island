import type { Aviso } from '../estado/avisos';
import type { Novidade, Pergunta } from '../estado/tipos';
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

/** O que falta para o primeiro pedido. */
export interface Preparo {
  avisoAceito: boolean;
  temChave: boolean;
  temPermissao: boolean;
}

/** `cumprido` vem do que o app fez, não do que o modelo diz ter feito. */
export interface Desfecho {
  resposta: string;
  cumprido: boolean;
  /** Um problema que ficou sem solução, contado pelo app. */
  motivo: string | null;
}

/** Os mesmos nomes de `Modo`, em gemini.rs. */
export type Ensaio = 'pergunta' | 'formulario';

export type Modo = 'leve' | 'padrao' | 'arduo';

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
  avisoAceito(): Promise<boolean>;
  aceitarAviso(): Promise<void>;
  /** Esta e as próximas rejeitam com uma `Falha`. */
  verPreparo(): Promise<Preparo>;
  guardarChave(chave: string): Promise<void>;
  apagarChave(): Promise<void>;
  /** Só responde quando o pedido termina. */
  controlarPc(pedido: string, modo: Modo): Promise<Desfecho>;
  aoAndar(acao: (passo: Aviso) => void): void;
  aoPerguntar(acao: (pergunta: Pergunta) => void): void;
  parar(): void;
  /** Ensaios sem o Gemini: `./npm run pergunta` e `./npm run formulario`. */
  aoEnsaiar(acao: (qual: Ensaio) => void): void;
  ensaiar(qual: Ensaio): Promise<Desfecho>;
  responder(numero: number, sim: boolean): void;
  abrirPaginaDaChave(): void;
  pedirPermissao(): void;
  definirArea(area: Area): void;
  registrarErro(mensagem: string): void;
}

export async function criarPonte(): Promise<Ponte> {
  if (import.meta.env.DEV && !('__TAURI_INTERNALS__' in window)) {
    return (await import('./navegador')).ponteDoNavegador();
  }
  return (await import('./nativa')).ponteNativa();
}
