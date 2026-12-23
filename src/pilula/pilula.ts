import type { Resumo } from '../estado/estado';
import type { Pergunta, Registro, Tela } from '../estado/tipos';
import { elemento } from './elemento';
import { contornoFlutuante, contornoNotch } from './forma';
import { desenharIcone } from './icones';
import { caixaPara, faixaDaCamera, type Caixa, type Medidas, type Tamanho } from './medidas';
import { Mola } from './mola';
import { haQuantoTempo } from './tempo';

/** A forma e os textos da pílula. Não decide nada: só mostra. */
export class Pilula {
  private readonly raiz = elemento('pilula');
  private readonly icone = elemento('icone');
  private readonly frase = elemento('frase');
  private readonly projeto = elemento('projeto');
  private readonly historico = elemento('historico');
  private readonly pergunta = elemento('pergunta');
  private readonly largura: Mola;
  private readonly altura: Mola;
  private tamanho: Tamanho = 'repouso';
  private linhas = 0;
  private iconeAtual = '';

  constructor(
    private medidas: Medidas,
    private readonly semMovimento: () => boolean,
  ) {
    const caixa = caixaPara(this.tamanho, medidas);
    this.largura = new Mola(caixa.largura);
    this.altura = new Mola(caixa.altura);
    this.aplicarAlvo(caixa);
    this.desenharForma(0);
  }

  mudarMedidas(medidas: Medidas): void {
    this.medidas = medidas;
    const caixa = caixaPara(this.tamanho, medidas, this.linhas);
    this.largura.saltar(caixa.largura);
    this.altura.saltar(caixa.altura);
    this.aplicarAlvo(caixa);
  }

  /** Começa a mudança de forma e devolve a caixa final. */
  mudarTamanho(tamanho: Tamanho, linhas: number, agora: number): Caixa {
    this.tamanho = tamanho;
    this.linhas = linhas;
    const caixa = caixaPara(tamanho, this.medidas, linhas);
    if (this.semMovimento()) {
      this.largura.saltar(caixa.largura);
      this.altura.saltar(caixa.altura);
    } else {
      this.largura.ir(caixa.largura, agora);
      this.altura.ir(caixa.altura, agora);
    }
    this.aplicarAlvo(caixa);
    return caixa;
  }

  parada(agora: number): boolean {
    return this.largura.parada(agora) && this.altura.parada(agora);
  }

  /** Recorta a pílula na forma deste instante e devolve o tamanho dela. */
  desenharForma(agora: number): Caixa {
    const caixa = {
      largura: Math.max(0, this.largura.valor(agora)),
      altura: Math.max(0, this.altura.valor(agora)),
    };
    const contorno = this.medidas.temNotch
      ? contornoNotch(caixa)
      : contornoFlutuante(caixa, this.medidas.margemTopo);
    this.raiz.style.clipPath = `path("${contorno}")`;
    return caixa;
  }

  mostrarResumo(resumo: Resumo): void {
    this.raiz.toggleAttribute('data-atencao', resumo.atencao);
    this.frase.textContent = resumo.frase;
    this.projeto.textContent = resumo.projeto;
    if (resumo.icone === this.iconeAtual) return;
    this.iconeAtual = resumo.icone;
    this.icone.replaceChildren(desenharIcone(resumo.icone));
  }

  /** Ao fechar, a tela antiga some junto com a pílula em vez de trocar de repente. */
  mostrarTela(tela: Tela): void {
    if (tela !== 'mar') this.raiz.dataset.tela = tela;
  }

  mostrarPedido(emAndamento: boolean, pergunta: Pergunta | null): void {
    this.raiz.toggleAttribute('data-guiando', emAndamento);
    if (pergunta) this.pergunta.textContent = `Posso clicar em “${pergunta.botao}”?`;
  }

  mostrarHistorico(registros: readonly Registro[], agora: number): void {
    this.historico.replaceChildren(...registros.map((registro) => linha(registro, agora)));
  }

  /** Os textos já nascem no lugar final: só a borda se move, eles não tremem. */
  private aplicarAlvo(caixa: Caixa): void {
    const { style, dataset } = this.raiz;
    dataset.tamanho = this.tamanho;
    style.setProperty('--largura', `${caixa.largura}px`);
    style.setProperty('--altura', `${caixa.altura}px`);
    style.setProperty('--topo', `${this.medidas.margemTopo}px`);
    style.setProperty('--faixa', `${faixaDaCamera(this.medidas)}px`);
  }
}

function linha(registro: Registro, agora: number): HTMLLIElement {
  const item = document.createElement('li');
  const frase = document.createElement('span');
  const quando = document.createElement('time');
  frase.textContent = registro.frase;
  quando.textContent = haQuantoTempo(registro.quando, agora);
  item.toggleAttribute('data-atencao', registro.icone === 'atencao');
  item.append(desenharIcone(registro.icone), frase, quando);
  return item;
}
