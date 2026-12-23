export function elemento<T extends HTMLElement = HTMLElement>(id: string): T {
  const encontrado = document.getElementById(id);
  if (!encontrado) throw new Error(`falta #${id} no index.html`);
  return encontrado as T;
}
