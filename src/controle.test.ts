import { expect, it } from 'vitest';
import { proximaTela } from './controle';

const pronto = { avisoAceito: true, temChave: true, temPermissao: true };

it('pede uma coisa de cada vez: aviso, chave, permissão e só então o pedido', () => {
  expect(proximaTela({ avisoAceito: false, temChave: false, temPermissao: false })).toBe('aviso');
  expect(proximaTela({ ...pronto, temChave: false, temPermissao: false })).toBe('chave');
  expect(proximaTela({ ...pronto, temPermissao: false })).toBe('permissao');
  expect(proximaTela(pronto)).toBe('pedido');
});
