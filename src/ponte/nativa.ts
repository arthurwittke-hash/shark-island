import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { Aviso } from '../estado/avisos';
import type { Novidade, Pergunta } from '../estado/tipos';
import type { Medidas } from '../pilula/medidas';
import type { Desenho, Ponte } from './ponte';

export function ponteNativa(): Ponte {
  const ouvir = <T>(evento: string, acao: (dados: T) => void) => {
    void listen<T>(evento, ({ payload }) => acao(payload));
  };
  return {
    medidas: () => invoke<Medidas | null>('obter_medidas'),
    desenho: () => invoke<Desenho>('obter_desenho'),
    aoMudarMedidas: (acao) => ouvir('medidas', acao),
    aoMudarDesenho: (acao) => ouvir('desenho', acao),
    aoReceber: (acao) => ouvir<Novidade>('novidade', acao),
    aoMoverMouse: (acao) => ouvir('mouse', acao),
    aoMostrar: (acao) => ouvir('mostrar', acao),
    aoEscrever: (acao) => ouvir('escrever', acao),
    usarTeclado: (usar) => void invoke('usar_teclado', { usar }),
    avisoAceito: () => invoke('aviso_aceito'),
    aceitarAviso: () => invoke('aceitar_aviso'),
    verPreparo: () => invoke('ver_preparo'),
    guardarChave: (chave) => invoke('guardar_chave', { chave }),
    apagarChave: () => invoke('apagar_chave'),
    controlarPc: (pedido, modo) => invoke('controlar_pc', { pedido, modo }),
    aoAndar: (acao) => ouvir<Aviso>('andamento', acao),
    aoPerguntar: (acao) => ouvir<Pergunta>('pergunta', acao),
    parar: () => void invoke('parar_pedido'),
    aoEnsaiar: (acao) => ouvir('ensaio', acao),
    ensaiar: (qual) => invoke(`ensaiar_${qual}`),
    responder: (numero, sim) => void invoke('responder_pergunta', { numero, sim }),
    abrirPaginaDaChave: () => void invoke('abrir_pagina_da_chave'),
    pedirPermissao: () => void invoke('pedir_permissao'),
    definirArea: (area) => void invoke('definir_area', { area }),
    registrarErro: (mensagem) => void invoke('registrar_erro', { mensagem }),
  };
}
