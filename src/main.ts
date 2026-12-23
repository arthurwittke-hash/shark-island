import * as logica from './estado/estado';
import { criarPonte, type Desenho, type Ponte } from './ponte/ponte';
import type { Medidas } from './pilula/medidas';
import { Pilula } from './pilula/pilula';
import { Ritmo, type Cadencia } from './ritmo';

const MEDIDAS_RESERVA: Medidas = { temNotch: false, larguraNotch: 0, alturaNotch: 0, margemTopo: 30 };
const ATUALIZAR_TEMPOS_MS = 10_000;

class App {
  private estado = logica.ESTADO_INICIAL;
  private alarme = 0;
  private readonly pilula: Pilula;
  private readonly ritmo = new Ritmo((agora) => this.quadro(agora));
  private readonly reduzirMovimento = matchMedia('(prefers-reduced-motion: reduce)');

  constructor(
    private readonly ponte: Ponte,
    private medidas: Medidas,
  ) {
    this.pilula = new Pilula(medidas, () => this.reduzirMovimento.matches);
    this.ligarEventos();
    this.atualizar(this.estado, true);
  }

  mudarDesenho({ pausado }: Desenho): void {
    this.atualizar(logica.pausar(this.estado, pausado), true);
  }

  private ligarEventos(): void {
    const { ponte } = this;
    ponte.aoReceber((novidade) => this.atualizar(logica.receber(this.estado, novidade, Date.now())));
    ponte.aoMoverMouse((dentro) => this.atualizar(logica.moverMouse(this.estado, dentro, Date.now())));
    ponte.aoMostrar(() => this.atualizar(logica.abrir(this.estado, Date.now())));
    ponte.aoMudarDesenho((desenho) => this.mudarDesenho(desenho));
    ponte.aoMudarMedidas((medidas) => {
      this.medidas = medidas;
      this.pilula.mudarMedidas(medidas);
      this.atualizar(this.estado, true);
    });
    document.addEventListener('click', () => this.atualizar(logica.alternar(this.estado, Date.now())));
    document.addEventListener('contextmenu', (evento) => evento.preventDefault());
    this.reduzirMovimento.addEventListener('change', () => this.atualizar(this.estado, true));
  }

  private atualizar(novo: logica.Estado, forcar = false): void {
    if (novo === this.estado && !forcar) return;
    this.estado = novo;
    const tamanho = logica.tamanhoDe(novo);
    const caixa = this.pilula.mudarTamanho(tamanho, performance.now() / 1000);
    this.ponte.definirArea({ ...caixa, topo: this.medidas.margemTopo });
    // Ao encolher, o texto antigo some junto com a pílula em vez de trocar de repente.
    if (tamanho === 'atividade' || tamanho === 'aberta') this.pilula.mostrarResumo(logica.resumoDe(novo));
    if (tamanho === 'aberta') this.pilula.mostrarHistorico(novo.historico, Date.now());
    this.agendar();
    this.ritmo.mudar(this.cadencia());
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

  private cadencia(): Cadencia {
    const agora = performance.now() / 1000;
    if (!this.pilula.parada(agora)) return 'atividade';
    return 'parado';
  }

  private quadro(agora: number): void {
    this.pilula.desenharForma(agora);
    this.ritmo.mudar(this.cadencia());
  }
}

async function iniciar(): Promise<void> {
  const ponte = await criarPonte();
  window.addEventListener('error', (evento) => ponte.registrarErro(evento.message));
  window.addEventListener('unhandledrejection', (evento) => ponte.registrarErro(String(evento.reason)));
  const app = new App(ponte, (await ponte.medidas()) ?? MEDIDAS_RESERVA);
  app.mudarDesenho(await ponte.desenho());
}

void iniciar();
