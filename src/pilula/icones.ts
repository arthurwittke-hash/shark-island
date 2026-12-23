import type { Icone } from '../estado/tipos';

/** Traços próprios numa grade de 16 pontos. */
const TRACOS: Record<Icone, string> = {
  ler: 'M8 4.4C6.6 3.3 4.7 3 2.5 3.2v8.9c2.2-.2 4.1.1 5.5 1.2 1.4-1.1 3.3-1.4 5.5-1.2V3.2C11.3 3 9.4 3.3 8 4.4Zm0 0v8.9',
  editar: 'm3 13 .7-2.9 7-7a1.55 1.55 0 0 1 2.2 2.2l-7 7L3 13Zm6.6-8.8 2.2 2.2',
  rodar: 'm3 4.5 3.5 3.5L3 11.5M8.5 12H13',
  buscar: 'M7 11.5a4.5 4.5 0 1 0 0-9 4.5 4.5 0 0 0 0 9Zm3.3-1.2 3.2 3.2',
  web: 'M8 13.5a5.5 5.5 0 1 0 0-11 5.5 5.5 0 0 0 0 11Zm0 0c-3-3-3-8 0-11 3 3 3 8 0 11ZM2.7 8h10.6',
  pensar: 'M2 6.4c1.5-1.6 3-1.6 4 0s2.5 1.6 4 0 2.5-1.6 4 0M2 10.4c1.5-1.6 3-1.6 4 0s2.5 1.6 4 0 2.5-1.6 4 0',
  ajudante: 'M4.5 7a2 2 0 1 0 0-4 2 2 0 0 0 0 4Zm7 6a2 2 0 1 0 0-4 2 2 0 0 0 0 4ZM4.5 7v1.5A2.5 2.5 0 0 0 7 11h2.5',
  atencao: 'M8 13.5a5.5 5.5 0 1 0 0-11 5.5 5.5 0 0 0 0 11ZM8 5.2v3.4M8 10.7v.1',
  pronto: 'm3 8.6 3.3 3.3L13 4.8',
};

const ESPACO_SVG = 'http://www.w3.org/2000/svg';

export function desenharIcone(icone: Icone): SVGSVGElement {
  const svg = document.createElementNS(ESPACO_SVG, 'svg');
  svg.setAttribute('viewBox', '0 0 16 16');
  svg.setAttribute('aria-hidden', 'true');
  const traco = document.createElementNS(ESPACO_SVG, 'path');
  traco.setAttribute('d', TRACOS[icone]);
  svg.append(traco);
  return svg;
}
