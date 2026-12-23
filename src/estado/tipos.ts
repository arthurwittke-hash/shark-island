export type Icone =
  | 'ler'
  | 'editar'
  | 'rodar'
  | 'buscar'
  | 'web'
  | 'pensar'
  | 'ajudante'
  | 'atencao'
  | 'pronto';

/** Evento já traduzido pelo app. Nunca traz comando, conteúdo ou caminho completo. */
export interface Novidade {
  tipo: 'pensando' | 'acao' | 'concluiu' | 'atencao' | 'fim' | 'interrompeu' | 'encerrou';
  frase: string;
  icone: Icone;
  projeto: string;
  /** Quem falou: a sessão ou um ajudante dela. */
  fonte: string;
  sessao: string;
  /** Ações seguidas do mesmo tipo dividem o grupo: "Editando 3 arquivos". */
  grupo: number;
}

export interface Registro {
  grupo: number;
  frase: string;
  icone: Icone;
  projeto: string;
  quando: number;
}

/** O que o tubarão deve sentir. */
export type Humor = 'calmo' | 'trabalhando' | 'chamando' | 'comemorando';

/** Uma pergunta de Sim ou Não. Os textos vêm da tela do Mac, não do que o modelo escreveu. */
export interface Pergunta {
  numero: number;
  botao: string;
  app: string;
  janela: string;
}

/** O que a pílula aberta mostra: o mar com as últimas ações ou uma tela do "Controlar PC". */
export type Tela = 'mar' | 'aviso' | 'chave' | 'permissao' | 'pedido' | 'pergunta';
