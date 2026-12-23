/** Trechos de shader usados pela água e pelo tubarão. */

/** Tudo em pontos: a origem é o canto superior esquerdo da cena. */
export const GLSL_QUADRO = /* glsl */ `
  uniform vec4 uQuadro;      // x, y (de baixo), largura, altura, em pixels
  uniform float uDensidade;  // pixels por ponto
  uniform float uLinha;      // altura da superfície, a partir do topo
  uniform float uTempo;
  uniform float uAgito;      // segundos desde a última abertura

  vec2 pontoNaCena() {
    vec2 p = (gl_FragCoord.xy - uQuadro.xy) / uDensidade;
    return vec2(p.x, uQuadro.w / uDensidade - p.y);
  }

  vec2 tamanhoDaCena() { return uQuadro.zw / uDensidade; }
`;

export const GLSL_RUIDO = /* glsl */ `
  float acaso(vec2 p) {
    p = fract(p * vec2(123.34, 345.45));
    p += dot(p, p + 34.345);
    return fract(p.x * p.y);
  }

  float ruido(vec2 p) {
    vec2 i = floor(p), f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(
      mix(acaso(i), acaso(i + vec2(1.0, 0.0)), f.x),
      mix(acaso(i + vec2(0.0, 1.0)), acaso(i + vec2(1.0, 1.0)), f.x),
      f.y);
  }
`;

/** Rede de luz: três camadas de ondas dobradas umas sobre as outras. */
export const GLSL_CAUSTICA = /* glsl */ `
  float caustica(vec2 p, float t) {
    float luz = 1.0;
    for (int i = 0; i < 3; i++) {
      float n = float(i);
      p = mat2(0.80, 0.60, -0.60, 0.80) * p * 1.18 + vec2(t * 0.11, -t * 0.07);
      vec2 dobra = p + 0.62 * vec2(sin(p.y * 1.7 + t * 0.55 + n), cos(p.x * 1.5 - t * 0.45 + n * 2.1));
      luz = min(luz, abs(sin(dobra.x) + cos(dobra.y)) * 0.75 + 0.05);
    }
    return pow(1.0 - clamp(luz, 0.0, 1.0), 5.0);
  }
`;

/** Cor da água num ponto da cena. O tubarão usa a mesma função para sumir no azul. */
export const GLSL_AGUA = /* glsl */ `
  const vec3 RASO = vec3(0.135, 0.415, 0.540);
  const vec3 MEIO = vec3(0.028, 0.205, 0.335);
  const vec3 FUNDO = vec3(0.005, 0.046, 0.098);

  float profundidade(vec2 p) {
    return clamp((p.y - uLinha) / max(1.0, tamanhoDaCena().y - uLinha), 0.0, 1.0);
  }

  vec3 corDaAgua(vec2 p) {
    float f = profundidade(p);
    vec3 cor = mix(RASO, MEIO, smoothstep(0.0, 0.42, f));
    return mix(cor, FUNDO, smoothstep(0.25, 1.0, f));
  }

  /** Feixes que descem da superfície e se abrem. */
  float feixes(vec2 p) {
    vec2 tamanho = tamanhoDaCena();
    float f = profundidade(p);
    float alturaAgua = tamanho.y - uLinha;
    float x = (p.x - tamanho.x * 0.62) / alturaAgua;
    float angulo = x / (0.75 + f * 0.9) - f * 0.22;
    float largos = ruido(vec2(angulo * 3.2 + uTempo * 0.05, uTempo * 0.09));
    float finos = ruido(vec2(angulo * 9.0 - uTempo * 0.08, uTempo * 0.13 + 7.0));
    float luz = smoothstep(0.42, 0.95, largos * 0.72 + finos * 0.38);
    return luz * pow(1.0 - f, 1.6) * exp(-x * x * 0.55);
  }
`;
