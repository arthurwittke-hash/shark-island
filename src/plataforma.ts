const NO_WINDOWS = navigator.userAgent.includes('Windows');

/** O que muda de um sistema para o outro nos textos da pílula. */
export const TEXTOS = NO_WINDOWS
  ? {
      cofre: 'no Gerenciador de Credenciais',
      cofreFechado: 'O Windows não abriu o cofre da chave',
      convite: 'Por enquanto, eu só abro apps. Qual você quer?',
    }
  : {
      cofre: 'nas Chaves do Mac',
      cofreFechado: 'As Chaves do Mac não abriram',
      convite: 'O que você quer que eu faça?',
    };
