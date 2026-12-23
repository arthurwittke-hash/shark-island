// Converte o tubarão original (OBJ + texturas 4K) num GLB leve.
// O original fica em modelo-tubarao/, fora do Git. Uso: ./npm run modelo
import { existsSync, mkdirSync, readFileSync, statSync } from 'node:fs';
import { dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { Document, NodeIO } from '@gltf-transform/core';
import { EXTTextureWebP, KHRMeshQuantization } from '@gltf-transform/extensions';
import { prune, quantize, simplifyPrimitive, weld } from '@gltf-transform/functions';
import { MeshoptSimplifier } from 'meshoptimizer';
import sharp from 'sharp';

const RAIZ = fileURLToPath(new URL('..', import.meta.url));
const ORIGINAL = `${RAIZ}modelo-tubarao/GreatWhiteShark_3D_Model/`;
const TEXTURAS = `${ORIGINAL}Textures/4k Textures/`;
const DESTINO = `${RAIZ}public/modelo/tubarao.glb`;
/** Do focinho à cauda, em unidades da cena. */
const COMPRIMENTO = 2;

/**
 * O original vem com a boca escancarada. Aqui a mandíbula gira para cima em torno
 * do canto da boca, com a pele do pescoço acompanhando aos poucos. Medidas do OBJ.
 */
const MANDIBULA = {
  graus: 22,
  eixo: { y: 0.35, z: 8.9 },
  pescoco: [7.2, 9.7],
  /** Linha entre os lábios: altura no canto da boca (z = 9,5) e quanto desce até a ponta. */
  labio: { z: 9.5, y: 0.22, queda: 0.27, transicao: 0.4 },
};

const PARTES = {
  corpo: { objeto: /Body/, textura: 'Grey/Normal/GreatWhiteShark_Grey', cor: 2048, relevo: 1024 },
  gengiva: { objeto: /Gums/, textura: 'Gums/GreatWhiteShark_Gums', cor: 256, sombra: 0.34 },
  dentes: { objeto: /Teeth/, textura: 'Teeth/GreatWhiteShark_Teeth', cor: 256, sombra: 0.72 },
  // A textura original dos olhos é uma cor lisa; basta o material.
  olhos: { objeto: /Eyes/, simplificar: 0.15 },
};

if (!existsSync(ORIGINAL)) {
  console.error('Não achei modelo-tubarao/GreatWhiteShark_3D_Model. Veja como baixar o tubarão no README.md.');
  process.exit(1);
}
mkdirSync(dirname(DESTINO), { recursive: true });

const documento = new Document();
documento.createExtension(EXTTextureWebP).setRequired(true);
documento.createExtension(KHRMeshQuantization).setRequired(true);
const buffer = documento.createBuffer();
const cena = documento.createScene('tubarao');

const objetos = lerObj(readFileSync(`${ORIGINAL}Meshes and Blender file/GreatWhiteShark.obj`, 'utf8'));
const ajuste = medirAjuste(objetos);
objetos.forEach(fecharBoca);
for (const [nome, parte] of Object.entries(PARTES)) {
  const malha = juntar(objetos.filter((objeto) => parte.objeto.test(objeto.nome)));
  const primitiva = documento
    .createPrimitive()
    .setMaterial(await criarMaterial(nome, parte))
    .setAttribute('POSITION', atributo('VEC3', ajustar(malha.posicoes)))
    .setAttribute('NORMAL', atributo('VEC3', malha.normais))
    .setAttribute('TEXCOORD_0', atributo('VEC2', malha.uvs));
  const mesh = documento.createMesh(nome).addPrimitive(primitiva);
  cena.addChild(documento.createNode(nome).setMesh(mesh));
}

await documento.transform(weld());
await simplificarPartes();
await documento.transform(prune(), quantize({ quantizationVolume: 'scene', quantizePosition: 14, quantizeNormal: 10 }));
await new NodeIO().registerExtensions([EXTTextureWebP, KHRMeshQuantization]).write(DESTINO, documento);
console.log(`${DESTINO}: ${Math.round(statSync(DESTINO).size / 1024)} KB, ${contarTriangulos()} triângulos`);

function lerObj(texto) {
  const v = [], vt = [], vn = [], objetos = [];
  for (const linha of texto.split('\n')) {
    const [tipo, ...valores] = linha.trim().split(/\s+/);
    if (tipo === 'v') v.push(valores.map(Number));
    else if (tipo === 'vt') vt.push([Number(valores[0]), 1 - Number(valores[1])]);
    else if (tipo === 'vn') vn.push(valores.map(Number));
    else if (tipo === 'o') objetos.push({ nome: valores[0], posicoes: [], uvs: [], normais: [] });
    else if (tipo === 'f') {
      const cantos = valores.map((canto) => canto.split('/').map((n) => Number(n) - 1));
      const objeto = objetos.at(-1);
      for (let i = 1; i < cantos.length - 1; i++) {
        for (const [p, t, n] of [cantos[0], cantos[i], cantos[i + 1]]) {
          objeto.posicoes.push(...v[p]);
          objeto.uvs.push(...vt[t]);
          objeto.normais.push(...vn[n]);
        }
      }
    }
  }
  return objetos;
}

function fecharBoca({ nome, posicoes, normais }) {
  const { graus, eixo } = MANDIBULA;
  for (let i = 0; i < posicoes.length; i += 3) {
    const [, y, z] = posicoes.slice(i, i + 3);
    const angulo = (graus * Math.PI * pesoDaMandibula(nome, y, z)) / 180;
    const [c, s] = [Math.cos(angulo), Math.sin(angulo)];
    posicoes[i + 1] = eixo.y + (y - eixo.y) * c + (z - eixo.z) * s;
    posicoes[i + 2] = eixo.z + (z - eixo.z) * c - (y - eixo.y) * s;
    const [ny, nz] = [normais[i + 1], normais[i + 2]];
    normais[i + 1] = ny * c + nz * s;
    normais[i + 2] = nz * c - ny * s;
  }
}

function pesoDaMandibula(nome, y, z) {
  if (/Eyes|UpperTeeth/.test(nome)) return 0;
  const { pescoco, labio } = MANDIBULA;
  const frente = degrau(pescoco[0], pescoco[1], z);
  if (/LowerTeeth/.test(nome)) return frente;
  const linha = labio.y - labio.queda * (z - labio.z);
  return frente * (1 - degrau(linha - labio.transicao, linha, y));
}

function degrau(inicio, fim, valor) {
  const x = Math.min(1, Math.max(0, (valor - inicio) / (fim - inicio)));
  return x * x * (3 - 2 * x);
}

/** Centraliza no eixo do corpo e põe o comprimento em COMPRIMENTO. O focinho aponta para +Z. */
function medirAjuste(objetos) {
  const { posicoes } = objetos.find((objeto) => PARTES.corpo.objeto.test(objeto.nome));
  const z = posicoes.filter((_, i) => i % 3 === 2);
  const [minimo, maximo] = z.reduce(([a, b], valor) => [Math.min(a, valor), Math.max(b, valor)], [Infinity, -Infinity]);
  return { escala: COMPRIMENTO / (maximo - minimo), centroZ: (minimo + maximo) / 2 };
}

function ajustar(posicoes) {
  return posicoes.map((valor, i) => (i % 3 === 2 ? valor - ajuste.centroZ : valor) * ajuste.escala);
}

function juntar(objetos) {
  return {
    posicoes: objetos.flatMap((objeto) => objeto.posicoes),
    uvs: objetos.flatMap((objeto) => objeto.uvs),
    normais: objetos.flatMap((objeto) => objeto.normais),
  };
}

function atributo(tipo, valores) {
  return documento.createAccessor().setType(tipo).setArray(new Float32Array(valores)).setBuffer(buffer);
}

async function criarMaterial(nome, parte) {
  // `sombra` escurece o que fica dentro da boca, onde a luz de cima não chega.
  const luz = parte.sombra ?? 1;
  const material = documento.createMaterial(nome).setMetallicFactor(0).setBaseColorFactor([luz, luz, luz, 1]);
  if (!parte.textura) return material.setBaseColorFactor([0.008, 0.009, 0.011, 1]).setRoughnessFactor(0.08);
  material.setBaseColorTexture(await textura(`${parte.textura}_BaseColor`, parte.cor, 86)).setRoughnessFactor(0.55);
  if (!parte.relevo) return material;
  return material
    .setNormalTexture(await textura(`${parte.textura}_Normal`, parte.relevo, 90))
    .setMetallicRoughnessTexture(await textura(`${parte.textura}_OcclusionRoughnessMetallic`, parte.relevo, 80))
    .setRoughnessFactor(1);
}

async function textura(arquivo, lado, qualidade) {
  const imagem = await sharp(`${TEXTURAS}${arquivo}.png`).removeAlpha().resize(lado, lado).webp({ quality: qualidade }).toBuffer();
  return documento.createTexture(arquivo).setMimeType('image/webp').setImage(new Uint8Array(imagem));
}

async function simplificarPartes() {
  await MeshoptSimplifier.ready;
  for (const malha of documento.getRoot().listMeshes()) {
    const proporcao = PARTES[malha.getName()].simplificar;
    if (!proporcao) continue;
    for (const primitiva of malha.listPrimitives()) {
      simplifyPrimitive(primitiva, { simplifier: MeshoptSimplifier, ratio: proporcao, error: 0.01 });
    }
  }
}

function contarTriangulos() {
  const primitivas = documento.getRoot().listMeshes().flatMap((malha) => malha.listPrimitives());
  return primitivas.reduce((total, primitiva) => total + primitiva.getIndices().getCount() / 3, 0);
}
