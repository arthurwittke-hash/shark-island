/** Medidas da tela, enviadas pelo macOS. Tudo em pontos. */
export interface Medidas {
  temNotch: boolean;
  larguraNotch: number;
  alturaNotch: number;
  margemTopo: number;
}

export type Tamanho = 'pausada' | 'repouso' | 'atividade' | 'guiando' | 'aberta' | 'controle';

export interface Caixa {
  largura: number;
  altura: number;
}

/** Janela transparente onde a pílula se move. Igual a LARGURA_PALCO/ALTURA_PALCO em painel.rs. */
export const PALCO: Caixa = { largura: 640, altura: 420 };

const ASA_REPOUSO = 62;
const ALTURA_REPOUSO_FLUTUANTE = 34;
const LARGURA_REPOUSO_FLUTUANTE = 168;
const LARGURA_ATIVIDADE = 392;
/** Mais larga para caber o botão Parar ao lado do tubarão. */
const LARGURA_GUIANDO = 480;
const ALTURA_ATIVIDADE = 64;
const LARGURA_ABERTA = 540;
/** Altura de água na pílula aberta. Abaixo dela vem a lista de ações. */
export const ALTURA_CENA_ABERTA = 218;
const ALTURA_LINHA = 26;
const RESPIRO_LISTA = 8;
/** Sem câmera para desviar, sobra só um respiro no topo. */
const FAIXA_FLUTUANTE = 6;

/** Altura no topo onde nada importante pode aparecer: ali fica a câmera. */
export function faixaDaCamera(medidas: Medidas): number {
  return medidas.temNotch ? medidas.alturaNotch : FAIXA_FLUTUANTE;
}

/** `linhas` é o tamanho do histórico: sem ações, a pílula aberta é só mar. */
export function caixaPara(tamanho: Tamanho, medidas: Medidas, linhas = 0): Caixa {
  const faixa = faixaDaCamera(medidas);
  switch (tamanho) {
    case 'pausada':
      return medidas.temNotch
        ? { largura: medidas.larguraNotch, altura: medidas.alturaNotch }
        : { largura: LARGURA_REPOUSO_FLUTUANTE, altura: 0 };
    case 'repouso':
      return medidas.temNotch
        ? { largura: medidas.larguraNotch + ASA_REPOUSO * 2, altura: medidas.alturaNotch }
        : { largura: LARGURA_REPOUSO_FLUTUANTE, altura: ALTURA_REPOUSO_FLUTUANTE };
    case 'atividade':
      return { largura: LARGURA_ATIVIDADE, altura: faixa + ALTURA_ATIVIDADE };
    case 'guiando':
      return { largura: LARGURA_GUIANDO, altura: faixa + ALTURA_ATIVIDADE };
    case 'controle':
      return { largura: LARGURA_ABERTA, altura: faixa + ALTURA_CENA_ABERTA };
    case 'aberta':
      return { largura: LARGURA_ABERTA, altura: faixa + ALTURA_CENA_ABERTA + alturaDaLista(linhas) };
  }
}

export function alturaDaLista(linhas: number): number {
  return linhas > 0 ? linhas * ALTURA_LINHA + RESPIRO_LISTA : 0;
}
