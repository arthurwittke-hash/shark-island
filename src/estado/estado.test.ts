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

  const guiando = e.guiar(pedido, TRABALHANDO);
  const passo = { frase: 'Abrindo Notas', detalhe: 'Passo 2', icone: 'ajudante' } as const;
  const pergunta = { numero: 1, botao: 'Enviar', app: 'Mail', janela: 'Nova mensagem' };

  it('mostra cada passo e depois o resultado', () => {
    const andando = e.andar(guiando, passo);
    expect(e.tamanhoDe(andando)).toBe('guiando');
    expect(e.humorDe(andando)).toBe('trabalhando');
    expect(e.resumoDe(andando)).toMatchObject({ frase: 'Abrindo Notas', projeto: 'Passo 2' });
    const fim = e.concluir(andando, avisoDoFim({ resposta: 'Escrevi oi.', cumprido: true, motivo: null }), 1);
    expect(e.resumoDe(fim)).toMatchObject({ frase: 'Pronto', projeto: 'Escrevi oi.' });
    expect(e.humorDe(fim)).toBe('comemorando');
    expect(e.andar(fim, passo)).toBe(fim);
  });

  it('as ações do Claude Code não escondem o passo nem o botão Parar', () => {
    const estado = e.receber(guiando, novidade('acao'), 0);
    expect(e.tamanhoDe(estado)).toBe('guiando');
    expect(e.resumoDe(estado).frase).toBe(TRABALHANDO.frase);
  });

  it('a pergunta fica na tela até a resposta, sem pegar o teclado', () => {
    const estado = e.perguntar(guiando, pergunta, 0);
    expect(e.resumoDe(estado)).toMatchObject({ projeto: 'Mail · Nova mensagem', atencao: true });
    expect(estado).toMatchObject({ tela: 'pergunta', escrevendo: false });
    expect(e.alternar(estado, 1)).toBe(estado);
    expect(e.passarTempo(estado, 600_000)).toBe(estado);
    expect(e.tamanhoDe(e.responder(estado))).toBe('guiando');
  });

  it('o fim do pedido leva a pergunta junto', () => {
    const estado = e.concluir(e.perguntar(guiando, pergunta, 0), avisoDaFalha('sem-resposta'), 1);
    expect(estado).toMatchObject({ guiando: null, pergunta: null, tela: 'mar' });
    expect(e.humorDe(estado)).toBe('calmo');
    expect(e.perguntar(estado, pergunta, 2)).toBe(estado);
  });

  it('uma falha não tira o app da pausa', () => {
    const estado = e.falharEm(e.pausar(guiando, true), 'pedido', avisoDaFalha('sem-internet'), 1);
    expect(e.tamanhoDe(estado)).toBe('pausada');
  });

  it('o motivo contado pelo app vale mais do que a resposta do modelo', () => {
    const desfecho = { resposta: 'Tudo certo!', cumprido: false };
    expect(avisoDoFim({ ...desfecho, motivo: 'Bloqueado.' }).detalhe).toBe('Bloqueado.');
    expect(avisoDoFim({ ...desfecho, motivo: null }).detalhe).toBe('Tudo certo!');
  });

  it('explica a falha na tela certa, sem pegar o teclado de volta', () => {
    const estado = e.falharEm(guiando, 'pedido', avisoDaFalha('limite-gratis'), 1);
    expect(e.resumoDe(estado)).toMatchObject({ frase: 'O limite grátis acabou por agora', atencao: false });
    expect(estado).toMatchObject({ escrevendo: false, mensagem: null, tela: 'pedido' });
    expect(avisoDaFalha(new Error('x')).frase).toBe('Algo deu errado');
  });
});
