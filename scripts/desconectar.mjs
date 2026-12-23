import { gravarAjustes, lerAjustes } from './ajustes.mjs';
import { desconectar, estaConectado } from './hooks.mjs';

const atual = lerAjustes();
if (!estaConectado(atual.ajustes)) {
  console.log('O Shark Island não estava conectado. Nada mudou.');
} else {
  const backup = gravarAjustes(atual, desconectar(atual.ajustes));
  console.log(`Desconectado. Seus outros hooks continuam em ${atual.caminho}`);
  console.log(`Backup: ${backup}`);
}
