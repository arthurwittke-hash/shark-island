import {
  avisoDaFalha,
  avisoDoFim,
  CHAVE_GUARDADA,
  CONFERINDO,
  PARANDO,
  TRABALHANDO,
  type Aviso,
  type Falha,
} from './estado/avisos';
import * as logica from './estado/estado';
import type { Pergunta, Tela } from './estado/tipos';
import { Campo } from './pilula/campo';
import { escolhaDeModo } from './modo';
import { elemento } from './pilula/elemento';
import { TEXTOS } from './plataforma';
import type { Desfecho, Ensaio, Ponte, Preparo } from './ponte/ponte';

type Mudar = (mudanca: (estado: logica.Estado, agora: number) => logica.Estado) => void;

/** Falhas que se resolvem em outra tela. As demais voltam ao pedido, com o texto intacto. */
const TELA_DA_FALHA: Partial<Record<Falha, Tela>> = {
  'aviso-pendente': 'aviso',
  'sem-chave': 'chave',
  'chave-recusada': 'chave',
  'sem-permissao': 'permissao',
};

/** A pessoa encerrou: basta contar, sem abrir o campo de novo. */
const ENCERRADO_PELA_PESSOA: ReadonlySet<unknown> = new Set<Falha>(['parado', 'negado', 'sem-resposta']);

/** A pergunta surge de repente: um clique que já vinha a caminho não pode virar um Sim. */
const TEMPO_PARA_LER_MS = 600;

/** No Windows, o foco sai e volta sozinho quando a pílula recebe o teclado. */
const TEMPO_PARA_O_FOCO_VOLTAR_MS = 150;

/** O botão "Controlar PC" e as telas dele. */
export class Controle {
  private readonly chave: Campo;
  private readonly pedido: Campo;
  private readonly respostas = [elemento<HTMLButtonElement>('sim'), elemento<HTMLButtonElement>('nao')];
  private pergunta = 0;
  private readonly modo = escolhaDeModo();

  constructor(
    private readonly ponte: Ponte,
    private readonly mudar: Mudar,
  ) {
    const comuns = {
      aoEntrar: () => mudar(logica.escrever),
      aoDesistir: () => mudar(logica.fechar),
    };
    this.chave = new Campo('tela-chave', { ...comuns, aoEnviar: (chave) => void this.guardarChave(chave) });
    this.pedido = new Campo('tela-pedido', { ...comuns, aoEnviar: (texto) => void this.enviar(texto) });
    window.addEventListener('blur', () => setTimeout(() => this.conferirSaida(), TEMPO_PARA_O_FOCO_VOLTAR_MS));
    this.pedido.convidar(TEXTOS.convite);
    this.ligarBotoes();
    ponte.aoAndar((passo) => mudar((estado) => logica.andar(estado, passo)));
    ponte.aoPerguntar((pergunta) => this.perguntar(pergunta));
    ponte.aoEnsaiar((qual) => void this.ensaiar(qual));
  }

  /** Na primeira vez, o aviso de privacidade aparece antes de qualquer outra coisa. */
  async avisarNaPrimeiraVez(): Promise<void> {
    if (!(await this.ponte.avisoAceito())) this.mostrar('aviso');
  }

  async abrir(): Promise<void> {
    try {
      this.mostrar(proximaTela(await this.ponte.verPreparo()));
    } catch (motivo) {
      this.falhar(motivo);
    }
  }

  focar(tela: Tela): void {
    if (tela === 'chave') this.chave.focar();
    if (tela === 'pedido') this.pedido.focar();
  }

  soltar(): void {
    this.chave.soltar();
    this.pedido.soltar();
  }

  private conferirSaida(): void {
    if (!document.hasFocus()) this.mudar(logica.pararDeEscrever);
  }

  private ligarBotoes(): void {
    const { ponte } = this;
    const aoClicar = (id: string, acao: () => unknown) =>
      elemento(id).addEventListener('click', () => void acao());
    aoClicar('controlar', () => this.abrir());
    aoClicar('aceitar-aviso', () => ponte.aceitarAviso().then(() => this.abrir()));
    aoClicar('criar-chave', () => ponte.abrirPaginaDaChave());
    aoClicar('apagar-chave', () => this.apagarChave());
    aoClicar('pedir-permissao', () => ponte.pedirPermissao());
    aoClicar('ja-permiti', () => this.abrir());
    aoClicar('trocar-chave', () => this.mostrar('chave'));
    aoClicar('parar', () => this.parar());
    aoClicar('sim', () => this.responder(true));
    aoClicar('nao', () => this.responder(false));
  }

  private perguntar(pergunta: Pergunta): void {
    this.pergunta = pergunta.numero;
    this.liberarRespostas(false);
    setTimeout(() => this.liberarRespostas(true), TEMPO_PARA_LER_MS);
    this.mudar((estado, agora) => logica.perguntar(estado, pergunta, agora));
  }

  private liberarRespostas(liberadas: boolean): void {
    for (const botao of this.respostas) botao.disabled = !liberadas;
  }

  private responder(sim: boolean): void {
    this.ponte.responder(this.pergunta, sim);
    this.mudar(logica.responder);
  }

  private parar(): void {
    this.ponte.parar();
    this.mudar((estado) => logica.andar(estado, PARANDO));
  }

  private contar(aviso: Aviso): void {
    this.mudar((estado, agora) => logica.concluir(estado, aviso, agora));
  }

  /** O pedido não deu certo: volta ao campo, com o texto intacto. */
  private voltarA(tela: Tela, aviso: Aviso): void {
    this.mudar((estado, agora) => logica.falharEm(estado, tela, aviso, agora));
  }

  private mostrar(tela: Tela): void {
    this.mudar((estado, agora) => logica.abrirTela(estado, tela, agora));
  }

  private falhar(motivo: unknown): void {
    const aviso = avisoDaFalha(motivo);
    if (ENCERRADO_PELA_PESSOA.has(motivo)) this.contar(aviso);
    else this.voltarA(TELA_DA_FALHA[motivo as Falha] ?? 'pedido', aviso);
  }

  private async guardarChave(chave: string): Promise<void> {
    this.chave.limpar();
    this.mudar((estado) => logica.comRecado(estado, CONFERINDO));
    try {
      await this.ponte.guardarChave(chave);
      await this.abrir();
      this.mudar((estado) => logica.comRecado(estado, CHAVE_GUARDADA));
    } catch (motivo) {
      this.mudar((estado) => logica.comRecado(estado, avisoDaFalha(motivo)));
    }
  }

  private async apagarChave(): Promise<void> {
    try {
      await this.ponte.apagarChave();
      this.mostrar('chave');
    } catch (motivo) {
      this.mudar((estado) => logica.comRecado(estado, avisoDaFalha(motivo)));
    }
  }

  private async enviar(texto: string): Promise<void> {
    const deuCerto = await this.acompanhar(() => this.ponte.controlarPc(texto, this.modo()));
    if (deuCerto) this.pedido.limpar(texto);
  }

  private async ensaiar(qual: Ensaio): Promise<void> {
    await this.acompanhar(() => this.ponte.ensaiar(qual));
  }

  /** Mostra o andamento de um pedido até o fim e diz se ele foi cumprido. */
  private async acompanhar(pedir: () => Promise<Desfecho>): Promise<boolean> {
    this.mudar((estado) => logica.guiar(estado, TRABALHANDO));
    try {
      const desfecho = await pedir();
      const aviso = avisoDoFim(desfecho);
      if (desfecho.cumprido) this.contar(aviso);
      else this.voltarA('pedido', aviso);
      return desfecho.cumprido;
    } catch (motivo) {
      this.falhar(motivo);
      return false;
    }
  }
}

export function proximaTela({ avisoAceito, temChave, temPermissao }: Preparo): Tela {
  if (!avisoAceito) return 'aviso';
  if (!temChave) return 'chave';
  return temPermissao ? 'pedido' : 'permissao';
}
