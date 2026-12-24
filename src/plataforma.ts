const NO_WINDOWS = navigator.userAgent.includes('Windows');

/** O que muda de um sistema para o outro nos textos da pílula. */
export const TEXTOS = NO_WINDOWS
  ? {
      cofre: 'no Gerenciador de Credenciais',
      cofreFechado: 'O Windows não abriu o cofre da chave',
    }
  : {
      cofre: 'nas Chaves do Mac',
      cofreFechado: 'As Chaves do Mac não abriram',
    };
