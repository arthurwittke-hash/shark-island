import { avisoDaRecusa, PEDIDO_ENTREGUE } from './estado/avisos';
import * as logica from './estado/estado';
import { Oceano } from './oceano/oceano';
import { criarPonte, type Desenho, type Ponte } from './ponte/ponte';
import { Campo } from './pilula/campo';
import type { Medidas, Tamanho } from './pilula/medidas';
import { Pilula } from './pilula/pilula';
import { Ritmo, type Cadencia } from './ritmo';

const MEDIDAS_RESERVA: Medidas = { temNotch: false, larguraNotch: 0, alturaNotch: 0, margemTopo: 30 };
const ATUALIZAR_TEMPOS_MS = 10_000;

class App {
  private estado = logica.ESTADO_INICIAL;
  private desenhoAtivo = true;
  private tamanho: Tamanho = 'repouso';
  private alarme = 0;
  private readonly oceano: Oceano;
  readonly pronto: Promise<void>;
  private readonly pilula: Pilula;
  private readonly campo = new Campo({
    aoEntrar: () => this.atualizar(logica.escrever(this.estado, Date.now())),
    aoSair: () => this.atualizar(logica.pararDeEscrever(this.estado, Date.now())),
    aoDesistir: () => this.atualizar(logica.fechar(this.estado)),
    aoEnviar: (texto) => void this.enviarPedido(texto),
  });
  private readonly ritmo = new Ritmo((agora) => this.quadro(agora));
  private readonly reduzirMovimento = matchMedia('(prefers-reduced-motion: reduce)');

  constructor(
    private readonly ponte: Ponte,
    private medidas: Medidas,
  ) {
    this.pilula = new Pilula(medidas, () => this.reduzirMovimento.matches);
    const canvas = document.querySelector<HTMLCanvasElement>('#oceano')!;
    this.oceano = new Oceano(canvas, medidas, this.pilula.desenharForma(0));
    this.pronto = this.oceano.pronto.then(
      () => this.ritmo.umQuadro(),
      (erro) => ponte.registrarErro(`o tubarão não carregou: ${erro}`),
    );
    this.ligarEventos();
    this.atualizar(this.estado, true);
  }

  mudarDesenho({ ativo, pausado }: Desenho): void {
    this.desenhoAtivo = ativo;
    this.atualizar(logica.pausar(this.estado, pausado), true);
  }

  /** Só para prints: para o relógio da cena num instante exato. */
  congelar(tempo: number): void {
    this.desenhoAtivo = false;
    this.ritmo.mudar('parado');
    this.oceano.avancarAte(tempo);
    this.ritmo.umQuadro();
  }

  private ligarEventos(): void {
    const { ponte } = this;
    ponte.aoReceber((novidade) => this.atualizar(logica.receber(this.estado, novidade, Date.now())));
    ponte.aoMoverMouse((dentro) => this.atualizar(logica.moverMouse(this.estado, dentro, Date.now())));
    ponte.aoMostrar(() => this.atualizar(logica.abrir(this.estado, Date.now())));
    ponte.aoEscrever(() => this.alternarEscrita());
    ponte.aoMudarDesenho((desenho) => this.mudarDesenho(desenho));
    ponte.aoMudarMedidas((medidas) => {
      this.medidas = medidas;
      this.pilula.mudarMedidas(medidas);
      this.oceano.mudarMedidas(medidas);
      this.atualizar(this.estado, true);
    });
    document.addEventListener('click', ({ target }) => {
      if (!this.campo.contem(target)) this.atualizar(logica.alternar(this.estado, Date.now()));
    });
    document.addEventListener('contextmenu', (evento) => evento.preventDefault());
    this.reduzirMovimento.addEventListener('change', () => this.atualizar(this.estado, true));
  }

  private alternarEscrita(): void {
    const { estado } = this;
    this.atualizar(estado.escrevendo ? logica.fechar(estado) : logica.escrever(estado, Date.now()));
  }

  private async enviarPedido(texto: string): Promise<void> {
    this.campo.marcarEnvio(true);
    try {
      await this.ponte.enviarPedido(texto);
      this.campo.limpar();
      this.atualizar(logica.avisar(logica.fechar(this.estado), PEDIDO_ENTREGUE, Date.now()));
    } catch (motivo) {
      this.atualizar(logica.avisar(this.estado, avisoDaRecusa(motivo), Date.now()));
    } finally {
      this.campo.marcarEnvio(false);
    }
  }

  private atualizar(novo: logica.Estado, forcar = false): void {
    if (novo === this.estado && !forcar) return;
    const mudouEscrita = novo.escrevendo !== this.estado.escrevendo;
    this.estado = novo;
    const tamanho = logica.tamanhoDe(novo);
    const agora = performance.now() / 1000;
    const caixa = this.pilula.mudarTamanho(tamanho, novo.historico.length, agora);
    const abriu = tamanho !== this.tamanho && tamanho !== 'repouso' && tamanho !== 'pausada';
    this.tamanho = tamanho;
    this.oceano.mudarTamanho(tamanho, caixa, agora, abriu, this.reduzirMovimento.matches);
    this.oceano.mudarHumor(logica.humorDe(novo), this.reduzirMovimento.matches);
    if (mudouEscrita) this.mudarEscrita(novo.escrevendo);
    this.ponte.definirArea({ ...caixa, topo: this.medidas.margemTopo });
    // Ao encolher, o texto antigo some junto com a pílula em vez de trocar de repente.
    if (tamanho === 'atividade' || tamanho === 'aberta') this.pilula.mostrarResumo(logica.resumoDe(novo));
    if (tamanho === 'aberta') this.pilula.mostrarHistorico(novo.historico, Date.now());
    this.agendar();
    this.ritmo.mudar(this.cadencia());
    this.ritmo.umQuadro();
  }

  private mudarEscrita(escrevendo: boolean): void {
    this.ponte.usarTeclado(escrevendo);
    if (escrevendo) this.campo.focar();
    else this.campo.soltar();
  }

  /** Um alarme só, para o próximo instante em que algo muda sozinho. */
  private agendar(): void {
    clearTimeout(this.alarme);
    const prazos: number[] = [];
    const vencimento = logica.proximoVencimento(this.estado);
    if (vencimento !== null) prazos.push(Math.max(0, vencimento - Date.now()));
    if (logica.estaAberta(this.estado)) prazos.push(ATUALIZAR_TEMPOS_MS);
    if (prazos.length === 0) return;
    this.alarme = window.setTimeout(
      () => this.atualizar(logica.passarTempo(this.estado, Date.now()), true),
      Math.min(...prazos),
    );
  }

  /** Só gasta bateria com o que se vê: nada pausado, metade dos quadros em repouso. */
  private cadencia(): Cadencia {
    if (!this.pilula.parada(performance.now() / 1000)) return 'atividade';
    if (!this.desenhoAtivo || this.reduzirMovimento.matches) return 'parado';
    return this.tamanho === 'repouso' ? 'repouso' : 'atividade';
  }

  private quadro(agora: number): void {
    const caixa = this.pilula.desenharForma(agora);
    this.oceano.desenhar(agora, caixa, this.reduzirMovimento.matches || !this.desenhoAtivo);
    this.ritmo.mudar(this.cadencia());
  }
}

async function iniciar(): Promise<void> {
  const ponte = await criarPonte();
  window.addEventListener('error', (evento) => ponte.registrarErro(evento.message));
  window.addEventListener('unhandledrejection', (evento) => ponte.registrarErro(String(evento.reason)));
  const app = new App(ponte, (await ponte.medidas()) ?? MEDIDAS_RESERVA);
  app.mudarDesenho(await ponte.desenho());
  await app.pronto;
  if (import.meta.env.DEV && 'previa' in window) window.previa.congelar = (tempo) => app.congelar(tempo);
}

void iniciar();
