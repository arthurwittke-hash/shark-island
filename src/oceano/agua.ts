import { Mesh, NormalBlending, PlaneGeometry, ShaderMaterial, type IUniform } from 'three';
import { GLSL_AGUA, GLSL_CAUSTICA, GLSL_QUADRO, GLSL_RUIDO } from './glsl';

export type UniformesDaCena = Record<
  'uQuadro' | 'uDensidade' | 'uLinha' | 'uTempo' | 'uAgito' | 'uCamera',
  IUniform
>;

const ORDEM_FUNDO = -10;
const ORDEM_MOLDURA = 100;

const VERTICE_TELA_CHEIA = /* glsl */ `
  void main() { gl_Position = vec4(position.xy, 0.0, 1.0); }
`;

const FRAGMENTO_AGUA = /* glsl */ `
  ${GLSL_QUADRO} ${GLSL_RUIDO} ${GLSL_CAUSTICA} ${GLSL_AGUA}

  void main() {
    vec2 p = pontoNaCena();
    float f = profundidade(p);
    float alturaAgua = tamanhoDaCena().y - uLinha;
    vec3 cor = corDaAgua(p);

    cor += vec3(0.32, 0.55, 0.62) * feixes(p) * 0.5;

    // Cáusticas suaves, achatadas perto da superfície como num teto de luz.
    vec2 teto = vec2(p.x / alturaAgua * 5.0, 2.2 / (f + 0.22));
    cor += vec3(0.38, 0.62, 0.68) * caustica(teto, uTempo) * exp(-f * 6.5) * 0.34;

    // Um grão mínimo evita faixas no degradê.
    cor += (acaso(gl_FragCoord.xy + fract(uTempo)) - 0.5) / 255.0 * 1.5;
    gl_FragColor = vec4(cor, 1.0);
  }
`;

/** Escurece as bordas e desenha a superfície por cima de tudo. */
const FRAGMENTO_MOLDURA = /* glsl */ `
  ${GLSL_QUADRO} ${GLSL_RUIDO}
  uniform vec2 uCamera;  // meia largura e altura da câmera

  float ondulacao(float x) {
    float calma = sin(x * 0.045 + uTempo * 0.9) * 0.9 + sin(x * 0.110 - uTempo * 1.3) * 0.45;
    float distancia = abs(x - tamanhoDaCena().x * 0.5);
    float frente = uAgito * 420.0;
    float anel = exp(-pow((distancia - frente) / 70.0, 2.0)) + 0.5 * exp(-distancia / 160.0);
    float impulso = sin(distancia * 0.085 - uAgito * 17.0) * anel * 6.0 * exp(-uAgito * 2.1);
    return calma + impulso;
  }

  void main() {
    vec2 p = pontoNaCena();
    vec2 tamanho = tamanhoDaCena();
    float alturaAgua = tamanho.y - uLinha;
    float abaixo = p.y - uLinha - ondulacao(p.x) * min(1.0, alturaAgua / 50.0);

    float margem = min(46.0, tamanho.y * 0.5);
    float lados = smoothstep(0.0, margem, p.x) * smoothstep(0.0, margem, tamanho.x - p.x);
    float base = smoothstep(0.0, min(64.0, alturaAgua * 0.42), tamanho.y - p.y);
    float dentro = smoothstep(-0.6, 0.8, abaixo);

    // A luz se apaga antes de chegar à câmera, para o recorte dela não aparecer.
    float ateCamera = abs(p.x - tamanho.x * 0.5) - uCamera.x;
    float naFaixa = 1.0 - smoothstep(uCamera.y - 1.0, uCamera.y + 1.0, p.y);
    float longe = mix(1.0, smoothstep(0.0, 18.0, ateCamera), naFaixa);

    // Sombra discreta atrás do texto, que fica no alto à esquerda.
    float atrasDoTexto = smoothstep(tamanho.x * 0.70, tamanho.x * 0.30, p.x)
      * (1.0 - smoothstep(uLinha + 30.0, uLinha + 135.0, p.y)) * smoothstep(20.0, 60.0, alturaAgua);
    float visivel = lados * base * dentro * longe * (1.0 - 0.62 * atrasDoTexto);

    // O fio de luz onde a água encontra o ar.
    float cintilar = 0.55 + 0.45 * ruido(vec2(p.x * 0.05 + uTempo * 0.5, uTempo * 0.4));
    float fio = exp(-abs(abaixo - 0.6) * 1.1) * cintilar * lados * base * longe * 0.6;
    gl_FragColor = vec4(vec3(0.70, 0.87, 0.92) * fio, 1.0 - visivel);
  }
`;

function telaCheia(uniforms: UniformesDaCena, fragmentShader: string, ordem: number): Mesh {
  const material = new ShaderMaterial({
    uniforms,
    vertexShader: VERTICE_TELA_CHEIA,
    fragmentShader,
    depthTest: false,
    depthWrite: false,
  });
  const malha = new Mesh(new PlaneGeometry(2, 2), material);
  malha.frustumCulled = false;
  malha.renderOrder = ordem;
  return malha;
}

export function criarAgua(uniforms: UniformesDaCena): Mesh {
  return telaCheia(uniforms, FRAGMENTO_AGUA, ORDEM_FUNDO);
}

export function criarMoldura(uniforms: UniformesDaCena): Mesh {
  const moldura = telaCheia(uniforms, FRAGMENTO_MOLDURA, ORDEM_MOLDURA);
  const material = moldura.material as ShaderMaterial;
  material.transparent = true;
  material.premultipliedAlpha = true;
  material.blending = NormalBlending;
  return moldura;
}
