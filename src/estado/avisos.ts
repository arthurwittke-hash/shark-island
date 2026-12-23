import type { Icone } from './tipos';

export type Recusa = 'invalido' | 'sem-sessao' | 'sem-resposta';

export interface Aviso {
  frase: string;
  detalhe: string;
  icone: Icone;
}

export const PEDIDO_ENTREGUE: Aviso = { frase: 'Pedido entregue ao Claude', detalhe: '', icone: 'pronto' };

const RECUSAS: Record<Recusa, Aviso> = {
  invalido: { frase: 'Escreva um pedido mais curto', detalhe: 'Até 2.000 letras', icone: 'editar' },
  'sem-sessao': {
    frase: 'O Claude não está aberto',
    detalhe: 'No Terminal, rode: ./npm run sessao',
    icone: 'rodar',
  },
  'sem-resposta': {
    frase: 'O Claude não confirmou o pedido',
    detalhe: 'Veja a sessão no Terminal antes de reenviar',
    icone: 'rodar',
  },
};

const FALHA_INESPERADA: Aviso = { frase: 'Não consegui enviar', detalhe: 'Tente de novo', icone: 'rodar' };

export function avisoDaRecusa(motivo: unknown): Aviso {
  return RECUSAS[motivo as Recusa] ?? FALHA_INESPERADA;
}
