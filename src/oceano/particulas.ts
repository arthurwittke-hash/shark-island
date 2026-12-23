import { AdditiveBlending, BufferAttribute, BufferGeometry, Points, ShaderMaterial, type IUniform } from 'three';
import type { UniformesDaCena } from './agua';

const TOTAL_POEIRA = 130;
const TOTAL_BOLHAS = 9;
const ORDEM_PARTICULAS = 50;

/** Mais `uAlcance` (metade da área visível, em unidades do mundo) e `uCorrente` (água já percorrida). */
export type UniformesDeParticulas = UniformesDaCena & Record<'uAlcance' | 'uCorrente', IUniform>;

const VERTICE = /* glsl */ `
  attribute vec4 semente;
  uniform vec2 uAlcance;
  uniform float uCorrente, uTempo, uDensidade;
  varying float vBrilho;
  varying float vBolha;

  void main() {
    vBolha = step(1.5, semente.w);
    float subida = uTempo * mix(0.012, 0.10 + semente.z * 0.05, vBolha);
    vec3 p;
    p.z = mix(-3.0, 2.0, semente.z);
    // Mais longe da câmera, a área visível é maior.
    vec2 area = uAlcance * (6.0 - p.z) / 6.0 * 2.2;
    p.x = (fract(semente.x + uCorrente * (0.06 + 0.05 * semente.z)) - 0.5) * area.x;
    p.y = (fract(semente.y + subida) - 0.5) * area.y;
    p.x += sin(uTempo * (0.3 + semente.x) + semente.y * 40.0) * mix(0.03, 0.02, vBolha);

    vec4 vista = modelViewMatrix * vec4(p, 1.0);
    gl_Position = projectionMatrix * vista;
    float perto = 6.0 / -vista.z;
    float tamanho = mix(0.7 + semente.x * 1.1, 2.0 + semente.x * 2.4, vBolha);
    gl_PointSize = tamanho * perto * uDensidade;
    float cintilar = 0.65 + 0.35 * sin(uTempo * (0.6 + semente.y) + semente.x * 30.0);
    vBrilho = mix(0.34, 0.6, vBolha) * cintilar * smoothstep(0.5, 1.1, perto);
  }
`;

const FRAGMENTO = /* glsl */ `
  varying float vBrilho;
  varying float vBolha;

  void main() {
    vec2 p = gl_PointCoord * 2.0 - 1.0;
    float raio = length(p);
    float grao = exp(-raio * raio * 3.2);
    float aro = smoothstep(0.55, 0.85, raio) * smoothstep(1.0, 0.9, raio) * 0.55;
    float reflexo = smoothstep(0.42, 0.0, length(p - vec2(-0.32, -0.36)));
    float forma = mix(grao, aro + reflexo, vBolha);
    gl_FragColor = vec4(vec3(0.62, 0.86, 0.95) * forma * vBrilho, 1.0);
  }
`;

export function criarParticulas(uniforms: UniformesDeParticulas): Points {
  const total = TOTAL_POEIRA + TOTAL_BOLHAS;
  const sementes = new Float32Array(total * 4);
  for (let i = 0; i < total; i++) {
    const tipo = i < TOTAL_POEIRA ? 1 : 2;
    sementes.set([espalhar(i, 0.7549), espalhar(i, 0.5698), espalhar(i, 0.3247), tipo], i * 4);
  }
  const geometria = new BufferGeometry();
  geometria.setAttribute('position', new BufferAttribute(new Float32Array(total * 3), 3));
  geometria.setAttribute('semente', new BufferAttribute(sementes, 4));
  const material = new ShaderMaterial({
    uniforms,
    vertexShader: VERTICE,
    fragmentShader: FRAGMENTO,
    transparent: true,
    depthWrite: false,
    blending: AdditiveBlending,
  });
  const pontos = new Points(geometria, material);
  pontos.frustumCulled = false;
  pontos.renderOrder = ORDEM_PARTICULAS;
  return pontos;
}

/** Sequência de baixa discrepância: parece acaso, mas não deixa buracos. */
function espalhar(indice: number, passo: number): number {
  return (0.5 + indice * passo) % 1;
}
