import { describe, expect, it } from 'vitest';
import { avisoDaFalha, avisoDoFim, TRABALHANDO } from './avisos';
import * as e from './estado';
import type { Novidade } from './tipos';

let grupo = 0;
const novidade = (tipo: Novidade['tipo'], extra: Partial<Novidade> = {}): Novidade => ({
  tipo,
  frase: tipo,
  icone: 'ler',
  projeto: 'app',
  fonte: 's1',
  sessao: 's1',
  grupo: ++grupo,
  ...extra,
});

describe('tamanho da pílula', () => {
  it('cresce com uma ação e volta sozinha ao repouso', () => {
    let estado = e.receber(e.ESTADO_INICIAL, novidade('acao'), 0);
    expect(e.tamanhoDe(estado)).toBe('atividade');
    estado = e.receber(estado, novidade('concluiu'), 1000);
    expect(e.tamanhoDe(e.passarTempo(estado, 1000 + e.DESCANSO_MS - 1))).toBe('atividade');
    expect(e.tamanhoDe(e.passarTempo(estado, 1000 + e.DESCANSO_MS))).toBe('repouso');
  });

  it('continua visível enquanto uma ação longa roda', () => {
    const estado = e.receber(e.ESTADO_INICIAL, novidade('acao'), 0);
    expect(e.tamanhoDe(e.passarTempo(estado, 120_000))).toBe('atividade');
  });

  it('abre e fecha com clique', () => {
    const aberta = e.alternar(e.ESTADO_INICIAL, 0);
    expect(e.tamanhoDe(aberta)).toBe('aberta');
    expect(e.tamanhoDe(e.alternar(aberta, 10))).toBe('repouso');
  });

  it('aberta, espera o mouse sair para fechar', () => {
    let estado = e.moverMouse(e.alternar(e.ESTADO_INICIAL, 0), true, 100);
    estado = e.passarTempo(estado, 60_000);
    expect(e.tamanhoDe(estado)).toBe('aberta');
    estado = e.moverMouse(estado, false, 60_000);
    expect(e.tamanhoDe(e.passarTempo(estado, 60_000 + e.FECHAR_APOS_MS))).toBe('repouso');
  });

  it('pausada ignora eventos', () => {
    const pausado = e.pausar(e.ESTADO_INICIAL, true);
    expect(e.tamanhoDe(e.receber(pausado, novidade('acao'), 0))).toBe('pausada');
    expect(e.tamanhoDe(e.pausar(pausado, false))).toBe('repouso');
  });
});

describe('Preciso de você', () => {
  const pedido = novidade('atencao', { frase: 'Preciso de você', icone: 'atencao' });

  it('tem prioridade sobre o trabalho de outra sessão', () => {
    let estado = e.receber(e.ESTADO_INICIAL, pedido, 0);
    estado = e.receber(estado, novidade('acao', { fonte: 's2', sessao: 's2' }), 5000);
    expect(e.humorDe(estado)).toBe('chamando');
    expect(e.resumoDe(estado)).toMatchObject({ frase: 'Preciso de você', atencao: true });
  });

  it('some quando a pessoa responde', () => {
    let estado = e.receber(e.ESTADO_INICIAL, pedido, 0);
    estado = e.receber(estado, novidade('concluiu'), 5000);
    expect(e.humorDe(estado)).toBe('calmo');
  });

  it('não é apagado por um evento anterior que chegou atrasado', () => {
    let estado = e.receber(e.ESTADO_INICIAL, pedido, 0);
    estado = e.receber(estado, novidade('acao'), e.ATRASO_TOLERADO_MS - 1);
    expect(e.humorDe(estado)).toBe('chamando');
  });

  it('some se a sessão for interrompida', () => {
    const estado = e.receber(e.ESTADO_INICIAL, pedido, 0);
    expect(e.tamanhoDe(e.receber(estado, novidade('interrompeu'), 100))).toBe('repouso');
  });
});

describe('fim do trabalho', () => {
  it('comemora e depois descansa', () => {
    const estado = e.receber(e.ESTADO_INICIAL, novidade('fim'), 0);
    expect(e.humorDe(estado)).toBe('comemorando');
    expect(e.tamanhoDe(e.passarTempo(estado, e.FIM_VISIVEL_MS))).toBe('repouso');
  });

  it('ignora sobras da mesma sessão, mas aceita um novo pedido', () => {
    const estado = e.receber(e.ESTADO_INICIAL, novidade('fim'), 0);
    expect(e.humorDe(e.receber(estado, novidade('acao'), 100))).toBe('comemorando');
    expect(e.humorDe(e.receber(estado, novidade('pensando'), 100))).toBe('trabalhando');
  });
});

describe('histórico', () => {
  it('guarda só as últimas 5 ações, da mais nova para a mais velha', () => {
    let estado = e.ESTADO_INICIAL;
    for (let i = 1; i <= 7; i++) estado = e.receber(estado, novidade('acao', { frase: `ação ${i}` }), i);
    expect(estado.historico.map((r) => r.frase)).toEqual(['ação 7', 'ação 6', 'ação 5', 'ação 4', 'ação 3']);
  });

  it('junta ações do mesmo grupo numa linha', () => {
    let estado = e.receber(e.ESTADO_INICIAL, novidade('acao', { grupo: 900, frase: 'Editando a.ts' }), 0);
    estado = e.receber(estado, novidade('acao', { grupo: 900, frase: 'Editando 2 arquivos' }), 1);
    expect(estado.historico.map((r) => r.frase)).toEqual(['Editando 2 arquivos']);
  });
});

describe('proximoVencimento', () => {
  it('não agenda nada quando está tudo parado', () => {
    expect(e.proximoVencimento(e.ESTADO_INICIAL)).toBeNull();
  });

  it('aponta para o prazo mais próximo', () => {
    const estado = e.alternar(e.receber(e.ESTADO_INICIAL, novidade('fim'), 0), 0);
    expect(e.proximoVencimento(estado)).toBe(e.FIM_VISIVEL_MS);
  });
});

describe('controlar o PC', () => {
  const pedido = e.abrirTela(e.ESTADO_INICIAL, 'pedido', 0);

  it('não fecha sozinha enquanto a pessoa escreve', () => {
    expect(e.tamanhoDe(e.passarTempo(pedido, 600_000))).toBe('controle');
    expect(e.proximoVencimento(pedido)).toBeNull();
  });

  it('volta a fechar sozinha quando o campo perde o teclado', () => {
    const estado = e.passarTempo(e.pararDeEscrever(pedido, 1000), 1000 + e.FECHAR_APOS_MS);
    expect(estado).toMatchObject({ tela: 'mar', fecharEm: null });
  });

  it('o aviso de privacidade espera ser lido, sem pegar o teclado', () => {
    const aviso = e.abrirTela(e.ESTADO_INICIAL, 'aviso', 0);
    expect(aviso.escrevendo).toBe(false);
    expect(e.tamanhoDe(e.passarTempo(aviso, 600_000))).toBe('controle');
  });

  it('fechar, clicar fora e pausar soltam o teclado e saem da tela', () => {
    for (const estado of [e.fechar(pedido), e.alternar(pedido, 1), e.pausar(pedido, true)]) {
      expect(estado).toMatchObject({ escrevendo: false, tela: 'mar' });
    }
  });

  it('mostra que está trabalhando e depois o resultado', () => {
    const trabalhando = e.trabalhar(e.fechar(pedido), TRABALHANDO, 0);
    expect(e.tamanhoDe(trabalhando)).toBe('atividade');
    expect(e.humorDe(trabalhando)).toBe('trabalhando');
    const fim = (cumprido: boolean) => e.concluir(trabalhando, avisoDoFim({ resposta: 'Escrevi oi.', cumprido }), 1);
    expect(e.resumoDe(fim(true))).toMatchObject({ frase: 'Pronto', projeto: 'Escrevi oi.' });
    expect(e.humorDe(fim(true))).toBe('comemorando');
    expect(e.resumoDe(fim(false))).toMatchObject({ frase: 'Não consegui terminar', atencao: false });
    expect(e.humorDe(fim(false))).toBe('calmo');
  });

  it('explica a falha na tela certa, sem pegar o teclado de volta', () => {
    const estado = e.falharEm(e.trabalhar(e.ESTADO_INICIAL, TRABALHANDO, 0), 'pedido', avisoDaFalha('limite-gratis'), 1);
    expect(e.resumoDe(estado)).toMatchObject({ frase: 'O limite grátis acabou por agora', atencao: false });
    expect(estado).toMatchObject({ escrevendo: false, mensagem: null, tela: 'pedido' });
    expect(avisoDaFalha(new Error('x')).frase).toBe('Algo deu errado');
  });
});
