import { gravarAjustes, lerAjustes } from './ajustes.mjs';
import { NO_WINDOWS } from './caminhos.mjs';
import { conectar } from './hooks.mjs';

const atual = lerAjustes();
const backup = gravarAjustes(atual, conectar(atual.ajustes));
console.log(`Conectado: ${atual.caminho}`);
if (backup) console.log(`Backup:    ${backup}`);
console.log('Abra uma nova sessão do Claude Code para os avisos começarem.');
console.log(`Para desfazer: ${NO_WINDOWS ? 'npm run desconectar, ou o arquivo Desconectar' : './npm run desconectar'}`);
