import { ACESFilmicToneMapping, PerspectiveCamera, Scene, Vector2, Vector4, WebGLRenderer } from 'three';
import type { Humor } from '../estado/tipos';
import { faixaDaCamera, PALCO, type Caixa, type Medidas, type Tamanho } from '../pilula/medidas';
import { Mola } from '../pilula/mola';
import { criarAgua, criarMoldura } from './agua';
import { alcanceVisivel, composicaoPara, enquadrar, quadroDaCena, type Quadro } from './enquadramento';
import { Comportamento } from './comportamento';
import { criarParticulas } from './particulas';
import { criarLuzes, Tubarao } from './tubarao';

const DENSIDADE_MAXIMA = 2;
const PASSO_MAXIMO = 0.1;
const PASSO_DE_PRINT = 1 / 60;
/** Tempo de agito que já equivale a água parada. */
const AGITO_CALMO = 10;
const LINHA_NO_REPOUSO = 5;
const LINHA_ABAIXO_DA_CAMERA = 4;
/** Quanto a pílula precisa crescer para a água sair de trás da câmera. */
const CRESCIMENTO_DA_LINHA = 40;

/** O pedaço de mar dentro da pílula. */
export class Oceano {
  private readonly renderizador: WebGLRenderer;
  private readonly cena = new Scene();
  private readonly camera = new PerspectiveCamera();
  private readonly uniformes = {
    uQuadro: { value: new Vector4() },
    uDensidade: { value: 1 },
    uLinha: { value: 0 },
    uTempo: { value: 0 },
    uAgito: { value: AGITO_CALMO },
    uAlcance: { value: new Vector2() },
    uCorrente: { value: 0 },
    uCamera: { value: new Vector2() },
  };
  private readonly centroX: Mola;
  private readonly centroY: Mola;
  private readonly escala: Mola;
  private tempo = 0;
  private ultimo = 0;
  private humor: Humor = 'calmo';
  /** A pose final depende do tamanho do quadro, então o salto espera o próximo desenho. */
  private saltarPose = false;
  private readonly tubarao = new Tubarao();
  private readonly comportamento = new Comportamento();
  /** Termina quando o tubarão está na água. Falha se o modelo não carregar. */
  readonly pronto: Promise<void>;

  constructor(
    canvas: HTMLCanvasElement,
    private medidas: Medidas,
    caixa: Caixa,
  ) {
    this.renderizador = new WebGLRenderer({ canvas, antialias: true, powerPreference: 'low-power' });
    this.renderizador.setPixelRatio(Math.min(devicePixelRatio, DENSIDADE_MAXIMA));
    this.renderizador.setSize(PALCO.largura, PALCO.altura, false);
    this.renderizador.setClearColor(0x000000);
    this.renderizador.setScissorTest(true);
    this.renderizador.toneMapping = ACESFilmicToneMapping;
    this.cena.add(criarAgua(this.uniformes), criarParticulas(this.uniformes), criarMoldura(this.uniformes));

    this.cena.add(...criarLuzes(), this.tubarao.raiz);
    this.pronto = this.tubarao.carregar(this.uniformes);
    this.mudarMedidas(medidas);

    const inicial = composicaoPara('repouso', caixa, faixaDaCamera(medidas));
    this.centroX = new Mola(inicial.centroX);
    this.centroY = new Mola(inicial.centroY);
    this.escala = new Mola(inicial.escala);
  }

  mudarMedidas(medidas: Medidas): void {
    this.medidas = medidas;
    this.uniformes.uCamera.value.set(medidas.larguraNotch / 2, medidas.alturaNotch);
  }

  /** Acompanha a pílula. Ao abrir, a superfície balança. */
  mudarTamanho(tamanho: Tamanho, caixa: Caixa, agora: number, abriu: boolean, saltar: boolean): void {
    const alvo = composicaoPara(tamanho, caixa, faixaDaCamera(this.medidas));
    const levar = (mola: Mola, valor: number) => (saltar ? mola.saltar(valor) : mola.ir(valor, agora));
    levar(this.centroX, alvo.centroX);
    levar(this.centroY, alvo.centroY);
    levar(this.escala, alvo.escala);
    if (abriu && !saltar) this.uniformes.uAgito.value = 0;
  }

  mudarHumor(humor: Humor, saltar: boolean): void {
    this.humor = humor;
    this.comportamento.mudarHumor(humor);
    this.saltarPose ||= saltar;
  }

  /** `parado` desenha o mesmo instante, para quem pediu menos movimento. */
  desenhar(agora: number, caixa: Caixa, parado: boolean): void {
    const passo = parado ? 0 : Math.min(PASSO_MAXIMO, Math.max(0, agora - this.ultimo));
    this.ultimo = agora;
    this.avancar(passo);

    const faixa = faixaDaCamera(this.medidas);
    const quadro = quadroDaCena(caixa, faixa, this.medidas.margemTopo);
    const escala = this.escala.valor(agora);
    enquadrar(this.camera, quadro, {
      centroX: this.centroX.valor(agora),
      centroY: this.centroY.valor(agora),
      escala,
    });
    const alcance = alcanceVisivel(quadro, escala);
    this.uniformes.uAlcance.value.set(alcance, quadro.altura / 2 / escala);
    this.uniformes.uLinha.value = linhaDaAgua(quadro, faixa);
    if (this.saltarPose) this.comportamento.saltar(alcance);
    this.saltarPose = false;
    this.tubarao.acompanhar(this.comportamento.corpo);
    this.recortar(quadro);
    this.renderizador.render(this.cena, this.camera);
  }

  /** Para prints: corre o tempo até um instante exato. */
  avancarAte(tempo: number): void {
    while (this.tempo < tempo) this.avancar(PASSO_DE_PRINT);
  }

  private avancar(passo: number): void {
    this.tempo += passo;
    this.uniformes.uTempo.value = this.tempo;
    this.uniformes.uAgito.value = Math.min(AGITO_CALMO, this.uniformes.uAgito.value + passo);
    this.uniformes.uCorrente.value += passo * CORRENTE[this.humor];
    this.comportamento.avancar(passo, this.uniformes.uAlcance.value.x);
  }

  private recortar(quadro: Quadro): void {
    const { x, largura, altura } = quadro;
    const deBaixo = PALCO.altura - quadro.y - altura;
    this.renderizador.setViewport(x, deBaixo, largura, altura);
    this.renderizador.setScissor(x, deBaixo, largura, altura);
    const densidade = this.renderizador.getPixelRatio();
    this.uniformes.uDensidade.value = densidade;
    this.uniformes.uQuadro.value.set(x, deBaixo, largura, altura).multiplyScalar(densidade);
  }
}

/** A que velocidade a água passa em cada humor. */
const CORRENTE: Record<Humor, number> = { calmo: 0.12, trabalhando: 1.1, chamando: 0.15, comemorando: 0.5 };

/** Na faixa da câmera a pílula é preta; a água começa logo abaixo dela. */
function linhaDaAgua(quadro: Quadro, faixa: number): number {
  const crescido = Math.min(1, Math.max(0, (quadro.altura - faixa) / CRESCIMENTO_DA_LINHA));
  return LINHA_NO_REPOUSO + (faixa + LINHA_ABAIXO_DA_CAMERA - LINHA_NO_REPOUSO) * crescido;
}
