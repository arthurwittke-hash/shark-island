import { avisoDaFalha, avisoDoFim, CHAVE_GUARDADA, CONFERINDO, TRABALHANDO, type Falha } from './estado/avisos';
import * as logica from './estado/estado';
import type { Tela } from './estado/tipos';
import { Campo } from './pilula/campo';
import { elemento } from './pilula/elemento';
import type { Ponte, Preparo } from './ponte/ponte';

type Mudar = (mudanca: (estado: logica.Estado, agora: number) => logica.Estado) => void;

/** Falhas que se resolvem em outra tela. As demais voltam ao pedido, com o texto intacto. */
const TELA_DA_FALHA: Partial<Record<Falha, Tela>> = {
  'aviso-pendente': 'aviso',
  'sem-chave': 'chave',
  'chave-recusada': 'chave',
  'sem-permissao': 'permissao',
};

/** O botão "Controlar PC" e as telas dele. */
export class Controle {
  private readonly chave: Campo;
  private readonly pedido: Campo;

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
    window.addEventListener('blur', () => mudar(logica.pararDeEscrever));
    this.ligarBotoes();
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
  }

  private mostrar(tela: Tela): void {
    this.mudar((estado, agora) => logica.abrirTela(estado, tela, agora));
  }

  private falhar(motivo: unknown): void {
    const tela = TELA_DA_FALHA[motivo as Falha] ?? 'pedido';
    this.mudar((estado, agora) => logica.falharEm(estado, tela, avisoDaFalha(motivo), agora));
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
    this.mudar((estado, agora) => logica.trabalhar(logica.fechar(estado), TRABALHANDO, agora));
    try {
      const desfecho = await this.ponte.controlarPc(texto);
      if (desfecho.cumprido) this.pedido.limpar(texto);
      this.mudar((estado, agora) => logica.concluir(estado, avisoDoFim(desfecho), agora));
    } catch (motivo) {
      this.falhar(motivo);
    }
  }
}

export function proximaTela({ avisoAceito, temChave, temPermissao }: Preparo): Tela {
  if (!avisoAceito) return 'aviso';
  if (!temChave) return 'chave';
  return temPermissao ? 'pedido' : 'permissao';
}
