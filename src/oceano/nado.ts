import type { IUniform, MeshStandardMaterial } from 'three';
import type { UniformesDaCena } from './agua';
import { GLSL_AGUA, GLSL_CAUSTICA, GLSL_QUADRO, GLSL_RUIDO } from './glsl';

/** Uma onda e um pouco mais cabe no corpo, como nos tubarões de nado rápido. */
export const ONDAS_NO_CORPO = 0.92;
export const AMPLITUDE_CABECA = 0.012;
export const AMPLITUDE_CAUDA = 0.17;
/** Quanto maior, mais o movimento se concentra na metade de trás. */
export const CONCENTRACAO = 2.3;

/** Amplitude lateral em cada ponto do corpo: 0 é o focinho, 1 é a ponta da cauda. */
export function amplitudeEm(corpo: number): number {
  return AMPLITUDE_CABECA + (AMPLITUDE_CAUDA - AMPLITUDE_CABECA) * corpo ** CONCENTRACAO;
}

export type UniformesDoNado = UniformesDaCena & Record<'uFase' | 'uForca' | 'uCurva', IUniform>;

const real = (numero: number) => numero.toFixed(4);

const GLSL_NADO = /* glsl */ `
  uniform float uFase, uForca, uCurva, uTempo;
  varying vec3 vMundo;

  /** Desvio lateral da coluna no ponto z. O modelo vai de z = 1 (focinho) a -1 (cauda). */
  float coluna(float z) {
    float corpo = clamp((1.0 - z) * 0.5, 0.0, 1.0);
    float amplitude = ${real(AMPLITUDE_CABECA)}
      + ${real(AMPLITUDE_CAUDA - AMPLITUDE_CABECA)} * pow(corpo, ${real(CONCENTRACAO)});
    float onda = sin(corpo * ${real(ONDAS_NO_CORPO * 2 * Math.PI)} - uFase);
    float volta = uCurva * 0.5 * (z - 0.15) * (z - 0.15);
    return onda * amplitude * uForca + volta;
  }

  /** Gira cada fatia do corpo junto com a coluna, para a pele não esticar. */
  mat2 giroDaFatia(float z) {
    const float PASSO = 0.01;
    float angulo = atan((coluna(z + PASSO) - coluna(z - PASSO)) / (2.0 * PASSO));
    float c = cos(angulo), s = sin(angulo);
    return mat2(c, -s, s, c);
  }

  /** As nadadeiras do peito planam: sobem e descem de leve nas pontas. */
  float planar(vec3 p) {
    float ponta = max(0.0, abs(p.x) - 0.15) * smoothstep(-0.25, 0.0, p.z) * smoothstep(0.55, 0.3, p.z);
    return ponta * (0.16 * sin(uFase * 0.5 - abs(p.x) * 3.0) - uCurva * 0.35 * sign(p.x));
  }
`;

const VERTICE_NORMAL = /* glsl */ `
  mat2 giro = giroDaFatia(position.z);
  vec3 objectNormal = vec3(normal);
  objectNormal.xz = giro * objectNormal.xz;
`;

const VERTICE_POSICAO = /* glsl */ `
  vec2 lateral = giro * vec2(position.x, 0.0);
  vec3 transformed = vec3(
    coluna(position.z) + lateral.x,
    position.y + planar(position),
    position.z + lateral.y);
  vMundo = (modelMatrix * vec4(transformed, 1.0)).xyz;
`;

/** Nas bordas o relevo pode apontar para trás e virar um fio preto; aqui ele volta a encarar a câmera. */
const FRAGMENTO_NORMAL = /* glsl */ `
  #include <normal_fragment_maps>
  vec3 olhar = normalize(vViewPosition);
  normal = normalize(normal + olhar * max(0.0, 0.12 - dot(normal, olhar)));
`;

const FRAGMENTO_LUZ = /* glsl */ `
  float paraCima = smoothstep(-0.05, 0.85, normal.y);

  // Cáusticas correndo pelas costas.
  float rede = caustica(vMundo.xz * 2.6 + vMundo.y * 0.8, uTempo * 1.4);
  outgoingLight += (diffuseColor.rgb + 0.05) * vec3(0.75, 1.0, 1.05) * rede * paraCima * 2.4 * uContorno;

  // Contorno azul-claro: a luz da superfície dobrando a borda do corpo.
  float borda = pow(1.0 - clamp(dot(normal, olhar), 0.0, 1.0), 3.2);
  outgoingLight += vec3(0.20, 0.52, 0.68) * uContorno * borda * (0.30 + 0.95 * smoothstep(-0.4, 0.8, normal.y));
  #include <opaque_fragment>
`;

/** Troca a névoa padrão pela cor exata da água atrás do tubarão. */
const FRAGMENTO_NEVOA = /* glsl */ `
  const float VISIBILIDADE = 5.5;
  const float DENSIDADE = 0.46;
  float nevoa = 1.0 - exp(-max(0.0, vViewPosition.z - VISIBILIDADE) * DENSIDADE);
  gl_FragColor.rgb = mix(gl_FragColor.rgb, corDaAgua(pontoNaCena()), nevoa);
`;

/**
 * Ensina um material comum a nadar e a viver debaixo d'água.
 * `contorno` vai de 0 a 1: a luz que contorna o corpo não entra na boca.
 */
export function mergulhar(material: MeshStandardMaterial, uniformes: UniformesDoNado, contorno: number): void {
  material.onBeforeCompile = (shader) => {
    Object.assign(shader.uniforms, uniformes, { uContorno: { value: contorno } });
    shader.vertexShader = shader.vertexShader
      .replace('#include <common>', `#include <common>\n${GLSL_NADO}`)
      .replace('#include <beginnormal_vertex>', VERTICE_NORMAL)
      .replace('#include <begin_vertex>', VERTICE_POSICAO);
    shader.fragmentShader = shader.fragmentShader
      .replace(
        '#include <common>',
        `#include <common>\nvarying vec3 vMundo;\nuniform float uContorno;\n${GLSL_QUADRO}${GLSL_RUIDO}${GLSL_CAUSTICA}${GLSL_AGUA}`,
      )
      .replace('#include <normal_fragment_maps>', FRAGMENTO_NORMAL)
      .replace('#include <opaque_fragment>', FRAGMENTO_LUZ)
      .replace('#include <fog_fragment>', FRAGMENTO_NEVOA);
  };
}
