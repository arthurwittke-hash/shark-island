import type { Desfecho } from '../ponte/ponte';
import { TEXTOS } from '../plataforma';
import type { Icone } from './tipos';

/** Os mesmos casos de `Falha`, em motor.rs. */
export type Falha =
  | 'aviso-pendente'
  | 'sem-chave'
  | 'sem-permissao'
  | 'pedido-invalido'
  | 'ja-trabalhando'
  | 'sem-internet'
  | 'chave-recusada'
  | 'conta-nao-verificada'
  | 'limite-gratis'
  | 'servico-ocupado'
  | 'resposta-estranha'
  | 'passos-demais'
  | 'cofre-fechado'
  | 'parado'
  | 'negado'
  | 'sem-resposta';

export interface Aviso {
  frase: string;
  detalhe: string;
  icone: Icone;
}

const falhou = (frase: string, detalhe: string): Aviso => ({ frase, detalhe, icone: 'atencao' });

const FALHAS: Record<Falha, Aviso> = {
  'aviso-pendente': falhou('Leia o aviso primeiro', 'Ele aparece só uma vez'),
  'sem-chave': falhou('Falta a chave do Gemini', 'Cole a chave para começar'),
  'sem-permissao': falhou('Falta a Acessibilidade', 'Ligue o Shark Island nos Ajustes'),
  'pedido-invalido': falhou('Não consegui ler o pedido', 'Escreva até 2.000 letras'),
  'ja-trabalhando': falhou('Ainda estou no pedido anterior', 'Espere ele terminar'),
  'sem-internet': falhou('Sem internet', 'Confira a conexão e tente de novo'),
  'chave-recusada': falhou('O Google recusou a chave', 'Se é nova, espere um minuto'),
  'conta-nao-verificada': falhou('O Google quer verificar a conta', 'Entre no AI Studio e siga o aviso'),
  'limite-gratis': falhou('O limite grátis acabou por agora', 'Espere ou tente o modo Leve'),
  'servico-ocupado': falhou('O Gemini está ocupado', 'Tente de novo em um minuto'),
  'resposta-estranha': falhou('Não entendi a resposta do Gemini', 'Tente de novo'),
  'passos-demais': falhou('Parei: estava dando voltas', 'Tente um pedido mais simples'),
  'cofre-fechado': falhou(TEXTOS.cofreFechado, 'Permita o acesso e tente de novo'),
  parado: falhou('Parei', 'O que já fiz continua feito'),
  negado: falhou('Não cliquei', 'O pedido terminou aqui'),
  'sem-resposta': falhou('Não cliquei', 'Ninguém respondeu à pergunta'),
};

const FALHA_INESPERADA = falhou('Algo deu errado', 'Tente de novo');

export function avisoDaFalha(motivo: unknown): Aviso {
  return FALHAS[motivo as Falha] ?? FALHA_INESPERADA;
}

/** O motivo contado pelo app vale mais do que a explicação do modelo. */
export function avisoDoFim({ resposta, cumprido, motivo }: Desfecho): Aviso {
  if (cumprido) return { frase: 'Pronto', detalhe: resposta, icone: 'pronto' };
  return falhou('Não consegui terminar', motivo ?? resposta);
}

export const TRABALHANDO: Aviso = { frase: 'Cuidando do seu pedido', detalhe: 'Controlar PC', icone: 'pensar' };
export const PARANDO: Aviso = { frase: 'Parando', detalhe: 'Controlar PC', icone: 'pensar' };
export const CONFERINDO: Aviso = { frase: 'Conferindo a chave', detalhe: 'Só um instante', icone: 'pensar' };
export const CHAVE_GUARDADA: Aviso = { frase: 'Chave guardada', detalhe: `Ela fica ${TEXTOS.cofre}`, icone: 'pronto' };
