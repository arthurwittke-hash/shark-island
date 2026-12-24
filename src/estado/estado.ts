import { TEXTOS } from '../plataforma';
import type { Aviso } from './avisos';
import type { Tamanho } from '../pilula/medidas';
import type { Humor, Novidade, Pergunta, Registro, Tela } from './tipos';

export const MAXIMO_HISTORICO = 5;
/** Depois de uma ação terminar, quanto a frase ainda fica na tela. */
export const DESCANSO_MS = 8_000;
/** Teto para ações longas, caso o aviso de fim nunca chegue. */
export const ACAO_LONGA_MS = 10 * 60_000;
export const FIM_VISIVEL_MS = 6_000;
/** Um pedido antigo demais provavelmente já foi resolvido em outro lugar. */
export const ATENCAO_MAXIMA_MS = 30 * 60_000;
/** Os hooks são assíncronos: um evento anterior pode chegar logo depois. */
export const ATRASO_TOLERADO_MS = 700;
/** Aberta sem o mouse em cima, fecha sozinha. */
export const FECHAR_APOS_MS = 2_500;
export const FECHAR_SEM_VISITA_MS = 9_000;
export const AVISO_VISIVEL_MS = 8_000;

interface Mensagem {
  frase: string;
  icone: Registro['icone'];
  projeto: string;
  humor: Humor;
  ate: number;
}

interface Pedido {
  novidade: Novidade;
  desde: number;
}

export interface Estado {
  readonly mensagem: Mensagem | null;
  readonly pedidos: ReadonlyMap<string, Pedido>;
  readonly fins: ReadonlyMap<string, number>;
  readonly historico: readonly Registro[];
  readonly pausado: boolean;
  readonly fecharEm: number | null;
  readonly mouseDentro: boolean;
  /** Com o campo de texto em uso, a pílula não fecha sozinha. */
  readonly escrevendo: boolean;
  readonly tela: Tela;
  /** Notícia sobre a tela atual, no lugar do título dela. */
  readonly recado: Aviso | null;
  /** O passo atual do "Controlar PC". Enquanto existir, o botão Parar fica à vista. */
  readonly guiando: Aviso | null;
  /** Espera um Sim ou Não. Nada fecha a pílula até a resposta. */
  readonly pergunta: Pergunta | null;
}

export const ESTADO_INICIAL: Estado = {
  mensagem: null,
  pedidos: new Map(),
  fins: new Map(),
  historico: [],
  pausado: false,
  fecharEm: null,
  mouseDentro: false,
  escrevendo: false,
  tela: 'mar',
  recado: null,
  guiando: null,
  pergunta: null,
};

export function receber(estado: Estado, novidade: Novidade, agora: number): Estado {
  if (estado.pausado || chegouAtrasada(estado, novidade, agora)) return estado;
  switch (novidade.tipo) {
    case 'pensando':
      return mostrar(semSessao(estado, novidade.sessao), novidade, 'trabalhando', agora + ACAO_LONGA_MS);
    case 'acao':
      return registrar(
        mostrar(semPedido(estado, novidade.fonte), novidade, 'trabalhando', agora + ACAO_LONGA_MS),
        novidade,
        agora,
      );
    case 'concluiu':
      return encurtar(semPedido(estado, novidade.fonte), agora + DESCANSO_MS);
    case 'atencao':
      return registrar(comPedido(estado, novidade, agora), novidade, agora);
    case 'fim': {
      const limpo = semSessao(estado, novidade.sessao);
      const fins = new Map(limpo.fins).set(novidade.sessao, agora);
      return registrar(
        mostrar({ ...limpo, fins }, novidade, 'comemorando', agora + FIM_VISIVEL_MS),
        novidade,
        agora,
      );
    }
    case 'interrompeu':
    case 'encerrou':
      return { ...semSessao(estado, novidade.sessao), mensagem: null };
  }
}

/** Uma ação velha não pode apagar um pedido novo nem um "Terminei". */
function chegouAtrasada(estado: Estado, novidade: Novidade, agora: number): boolean {
  if (novidade.tipo !== 'acao' && novidade.tipo !== 'concluiu') return false;
  const pedido = estado.pedidos.get(novidade.fonte)?.desde ?? -Infinity;
  const fim = estado.fins.get(novidade.sessao) ?? -Infinity;
  return agora - Math.max(pedido, fim) < ATRASO_TOLERADO_MS;
}

function mostrar(estado: Estado, novidade: Novidade, humor: Humor, ate: number): Estado {
  const { frase, icone, projeto } = novidade;
  return { ...estado, mensagem: { frase, icone, projeto, humor, ate } };
}

function encurtar(estado: Estado, ate: number): Estado {
  if (!estado.mensagem || estado.mensagem.humor !== 'trabalhando') return estado;
  return { ...estado, mensagem: { ...estado.mensagem, ate } };
}

function comPedido(estado: Estado, novidade: Novidade, agora: number): Estado {
  return {
    ...estado,
    pedidos: new Map(estado.pedidos).set(novidade.fonte, { novidade, desde: agora }),
  };
}

function semPedido(estado: Estado, fonte: string): Estado {
  if (!estado.pedidos.has(fonte)) return estado;
  const pedidos = new Map(estado.pedidos);
  pedidos.delete(fonte);
  return { ...estado, pedidos };
}

function semSessao(estado: Estado, sessao: string): Estado {
  const pedidos = new Map([...estado.pedidos].filter(([, p]) => p.novidade.sessao !== sessao));
  const fins = new Map(estado.fins);
  fins.delete(sessao);
  return { ...estado, pedidos, fins };
}

function registrar(estado: Estado, novidade: Novidade, agora: number): Estado {
  const { grupo, frase, icone, projeto } = novidade;
  const anteriores = estado.historico.filter((registro) => registro.grupo !== grupo);
  const historico = [{ grupo, frase, icone, projeto, quando: agora }, ...anteriores];
  return { ...estado, historico: historico.slice(0, MAXIMO_HISTORICO) };
}

/** Avança o relógio: apaga o que venceu e fecha a pílula esquecida. */
export function passarTempo(estado: Estado, agora: number): Estado {
  let novo = estado;
  if (novo.mensagem && novo.mensagem.ate <= agora) novo = { ...novo, mensagem: null };
  if (novo.fecharEm !== null && !emUso(novo) && novo.fecharEm <= agora) {
    novo = fechar(novo);
  }
  const vencidos = [...novo.pedidos].filter(([, p]) => agora - p.desde >= ATENCAO_MAXIMA_MS);
  for (const [fonte] of vencidos) novo = semPedido(novo, fonte);
  return novo;
}

/** Quando `passarTempo` terá algo a fazer, ou null se nada vai vencer. */
export function proximoVencimento(estado: Estado): number | null {
  const prazos = [...estado.pedidos.values()].map((pedido) => pedido.desde + ATENCAO_MAXIMA_MS);
  if (estado.mensagem) prazos.push(estado.mensagem.ate);
  if (estado.fecharEm !== null && !emUso(estado)) prazos.push(estado.fecharEm);
  return prazos.length > 0 ? Math.min(...prazos) : null;
}

function emUso(estado: Estado): boolean {
  return estado.mouseDentro || estado.escrevendo || estado.tela === 'aviso' || estado.pergunta !== null;
}

export function abrir(estado: Estado, agora: number): Estado {
  return { ...estado, pausado: false, fecharEm: agora + FECHAR_SEM_VISITA_MS };
}

export function alternar(estado: Estado, agora: number): Estado {
  if (estado.pausado || estado.pergunta) return estado;
  return estaAberta(estado) ? fechar(estado) : abrir(estado, agora);
}

export function fechar(estado: Estado): Estado {
  return { ...estado, fecharEm: null, escrevendo: false, tela: 'mar', recado: null };
}

/** As telas com campo de texto já abrem com o teclado nele. */
export function abrirTela(estado: Estado, tela: Tela, agora: number): Estado {
  if (estado.guiando) return estado;
  const escrevendo = tela === 'chave' || tela === 'pedido';
  return { ...abrir(estado, agora), tela, recado: null, escrevendo };
}

/** Abre sem pegar o teclado: a pessoa pode estar escrevendo em outro app. */
export function falharEm(estado: Estado, tela: Tela, recado: Aviso, agora: number): Estado {
  const parado = pararDeGuiar(estado);
  if (estado.pausado) return parado;
  return { ...abrir(parado, agora), mensagem: null, tela, recado, escrevendo: false };
}

export function comRecado(estado: Estado, recado: Aviso): Estado {
  return { ...estado, recado };
}

export function escrever(estado: Estado, agora: number): Estado {
  return estado.escrevendo ? estado : { ...abrir(estado, agora), escrevendo: true };
}

export function pararDeEscrever(estado: Estado, agora: number): Estado {
  return estado.escrevendo ? { ...estado, escrevendo: false, fecharEm: agora + FECHAR_APOS_MS } : estado;
}

/** Um pedido começou: a pílula fecha e passa a mostrar os passos. */
export function guiar(estado: Estado, passo: Aviso): Estado {
  return { ...fechar(estado), guiando: passo };
}

/** Um passo que chega depois do fim não traz o botão Parar de volta. */
export function andar(estado: Estado, passo: Aviso): Estado {
  return estado.guiando ? { ...estado, guiando: passo } : estado;
}

export function perguntar(estado: Estado, pergunta: Pergunta, agora: number): Estado {
  if (!estado.guiando) return estado;
  return { ...abrir(estado, agora), tela: 'pergunta', recado: null, escrevendo: false, pergunta };
}

export function responder(estado: Estado): Estado {
  return estado.pergunta ? { ...fechar(estado), pergunta: null } : estado;
}

function pararDeGuiar(estado: Estado): Estado {
  return { ...responder(estado), guiando: null };
}

export function concluir(estado: Estado, { frase, detalhe, icone }: Aviso, agora: number): Estado {
  const humor = icone === 'pronto' ? 'comemorando' : 'calmo';
  const mensagem = { frase, icone, projeto: detalhe, humor, ate: agora + AVISO_VISIVEL_MS } as const;
  return { ...pararDeGuiar(estado), mensagem };
}

export function moverMouse(estado: Estado, dentro: boolean, agora: number): Estado {
  const saiuDaAberta = !dentro && estaAberta(estado);
  return {
    ...estado,
    mouseDentro: dentro,
    fecharEm: saiuDaAberta ? agora + FECHAR_APOS_MS : estado.fecharEm,
  };
}

export function pausar(estado: Estado, pausado: boolean): Estado {
  if (pausado === estado.pausado) return estado;
  return pausado
    ? { ...ESTADO_INICIAL, historico: estado.historico, mouseDentro: estado.mouseDentro, pausado }
    : { ...estado, pausado };
}

export function estaAberta(estado: Estado): boolean {
  return estado.fecharEm !== null;
}

function pedidoAtual(estado: Estado): Pedido | undefined {
  return [...estado.pedidos.values()].at(-1);
}

export function tamanhoDe(estado: Estado): Tamanho {
  if (estado.pausado) return 'pausada';
  if (estaAberta(estado)) return estado.tela === 'mar' ? 'aberta' : 'controle';
  if (estado.guiando) return 'guiando';
  return estado.pedidos.size > 0 || estado.mensagem ? 'atividade' : 'repouso';
}

export function humorDe(estado: Estado): Humor {
  // Ao lado do texto ele nada no lugar, sem passar na frente das letras.
  if (tamanhoDe(estado) === 'controle') return 'trabalhando';
  if (estado.pedidos.size > 0) return 'chamando';
  if (estado.guiando) return 'trabalhando';
  return estado.mensagem?.humor ?? 'calmo';
}

export interface Resumo {
  frase: string;
  icone: Registro['icone'];
  projeto: string;
  atencao: boolean;
}

const TITULOS: Record<Exclude<Tela, 'mar' | 'pergunta'>, Aviso> = {
  aviso: { frase: 'Antes de começar', detalhe: 'Sobre a sua privacidade', icone: 'ler' },
  chave: { frase: 'Chave do Gemini', detalhe: `Fica guardada ${TEXTOS.cofre}`, icone: 'editar' },
  permissao: { frase: 'Falta uma permissão', detalhe: 'Acessibilidade do macOS', icone: 'atencao' },
  pedido: { frase: 'Controlar PC', detalhe: 'Gemini, plano grátis', icone: 'ajudante' },
};

const RESUMO_CALMO: Resumo = { frase: 'Tudo calmo por aqui', icone: 'pronto', projeto: '', atencao: false };

/** O que depende da pessoa vem antes de tudo. */
export function resumoDe(estado: Estado): Resumo {
  if (estado.pergunta) {
    const { app, janela } = estado.pergunta;
    const projeto = [app, janela].filter(Boolean).join(' · ');
    return { frase: 'Preciso de você', icone: 'atencao', projeto, atencao: true };
  }
  if (estaAberta(estado) && estado.tela !== 'mar' && estado.tela !== 'pergunta') {
    const { frase, detalhe, icone } = estado.recado ?? TITULOS[estado.tela];
    return { frase, icone, projeto: detalhe, atencao: false };
  }
  const pedido = pedidoAtual(estado);
  if (pedido) {
    const { frase, icone, projeto } = pedido.novidade;
    return { frase, icone, projeto, atencao: true };
  }
  if (estado.guiando) {
    const { frase, icone, detalhe } = estado.guiando;
    return { frase, icone, projeto: detalhe, atencao: false };
  }
  if (!estado.mensagem) return RESUMO_CALMO;
  const { frase, icone, projeto } = estado.mensagem;
  return { frase, icone, projeto, atencao: false };
}
