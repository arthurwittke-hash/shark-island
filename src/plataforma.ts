/** O Controlar PC ainda não existe no Windows. Lá, o botão e as telas dele ficam escondidos. */
export const TEM_CONTROLE = !navigator.userAgent.includes('Windows');
