import { expect, it } from 'vitest';
import { modoValido } from './modo';

it('usa o padrão quando não há escolha guardada ou ela é desconhecida', () => {
  expect(modoValido('leve')).toBe('leve');
  expect(modoValido('arduo')).toBe('arduo');
  for (const outro of [null, '', 'turbo']) expect(modoValido(outro)).toBe('padrao');
});
