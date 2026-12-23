/** Prévia no navegador, só em desenvolvimento: finge o macOS para testes e prints. */
import type { Aviso, Falha } from '../estado/avisos';
import type { Novidade, Pergunta } from '../estado/tipos';
import type { Medidas } from '../pilula/medidas';
import type { Desenho, Ponte, Preparo } from './ponte';

const MEDIDAS_14_POLEGADAS: Medidas = { temNotch: true, larguraNotch: 185, alturaNotch: 32, margemTopo: 0 };
const MEDIDAS_SEM_NOTCH: Medidas = { temNotch: false, larguraNotch: 0, alturaNotch: 0, margemTopo: 30 };

export interface Previa {
  receber(novidade: Partial<Novidade>): void;
  desenhar(desenho: Desenho): void;
  mostrar(): void;
  mouse(dentro: boolean): void;
  escrever(): void;
  preparar(preparo: Partial<Preparo>): void;
  /** Com um motivo, os próximos pedidos falham. */
  falhar(motivo: Falha | null): void;
  /** O próximo pedido fica em andamento até alguém parar ou responder. */
  demorar(): void;
  andar(passo: Aviso): void;
  perguntar(pergunta: Pergunta): void;
  /** Congela o relógio da cena num instante, em segundos. */
  congelar?(tempo: number): void;
}

declare global {
  interface Window {
    previa: Previa;
  }
}

const NOVIDADE_PADRAO: Novidade = {
  tipo: 'acao',
  frase: 'Lendo main.ts',
  icone: 'ler',
  projeto: 'shark-island',
  fonte: 'previa',
  sessao: 'previa',
  grupo: 0,
};

export function ponteDoNavegador(): Ponte {
  const semNotch = new URLSearchParams(location.search).has('sem-notch');
  const medidas = semNotch ? MEDIDAS_SEM_NOTCH : MEDIDAS_14_POLEGADAS;
  let grupo = 0;
  let aoReceber = (_: Novidade): void => {};
  let aoDesenhar = (_: Desenho): void => {};
  let aoMostrar = (): void => {};
  let aoMouse = (_: boolean): void => {};
  let aoEscrever = (): void => {};
  let aoAndar = (_: Aviso): void => {};
  let aoPerguntar = (_: Pergunta): void => {};
  let terminar = (_: Falha | null): void => {};
  let demorado = false;
  let falha: Falha | null = null;
  let preparo: Preparo = { avisoAceito: true, temChave: true, temPermissao: true };
  const responder = <T>(valor: T): Promise<T> => (falha ? Promise.reject(falha) : Promise.resolve(valor));

  window.previa = {
    receber: (parte) => aoReceber({ ...NOVIDADE_PADRAO, grupo: ++grupo, ...parte }),
    desenhar: (desenho) => aoDesenhar(desenho),
    mostrar: () => aoMostrar(),
    mouse: (dentro) => aoMouse(dentro),
    escrever: () => aoEscrever(),
    preparar: (parte) => (preparo = { ...preparo, ...parte }),
    falhar: (motivo) => (falha = motivo),
    demorar: () => (demorado = true),
    andar: (passo) => aoAndar(passo),
    perguntar: (pergunta) => aoPerguntar(pergunta),
  };
  montarMesa(medidas);

  return {
    medidas: async () => medidas,
    desenho: async () => ({ ativo: true, pausado: false }),
    aoMudarMedidas: () => {},
    aoMudarDesenho: (acao) => (aoDesenhar = acao),
    aoReceber: (acao) => (aoReceber = acao),
    aoMoverMouse: (acao) => (aoMouse = acao),
    aoMostrar: (acao) => (aoMostrar = acao),
    aoEscrever: (acao) => (aoEscrever = acao),
    usarTeclado: () => {},
    avisoAceito: async () => preparo.avisoAceito,
    aceitarAviso: async () => void (preparo.avisoAceito = true),
    verPreparo: async () => preparo,
    guardarChave: () => responder(undefined).then(() => void (preparo.temChave = true)),
    apagarChave: () => responder(undefined).then(() => void (preparo.temChave = false)),
    controlarPc: async () => {
      if (demorado) falha = await new Promise<Falha | null>((pronto) => (terminar = pronto));
      return responder({ resposta: 'Escrevi oi no Editor de Texto.', cumprido: true, motivo: null });
    },
    aoAndar: (acao) => (aoAndar = acao),
    aoPerguntar: (acao) => (aoPerguntar = acao),
    parar: () => terminar('parado'),
    aoEnsaiar: () => {},
    ensaiar: () => responder({ resposta: 'Você disse Sim.', cumprido: true, motivo: null }),
    responder: (_, sim) => terminar(sim ? null : 'negado'),
    abrirPaginaDaChave: () => {},
    pedirPermissao: () => {},
    definirArea: () => {},
    registrarErro: (mensagem) => console.error(mensagem),
  };
}

/** Papel de parede e câmera de mentira, para julgar a pílula em contexto. */
function montarMesa(medidas: Medidas): void {
  document.documentElement.style.background = 'linear-gradient(#b9c6cf, #7d8f9c) fixed';
  if (!medidas.temNotch) return;
  const camera = document.createElement('div');
  camera.style.cssText = `position:fixed;top:0;left:50%;translate:-50%;z-index:9;pointer-events:none;
    width:${medidas.larguraNotch}px;height:${medidas.alturaNotch}px;background:#000;border-radius:0 0 10px 10px`;
  document.body.append(camera);
}
