import {
  DirectionalLight,
  Group,
  HemisphereLight,
  Mesh,
  MeshStandardMaterial,
  type IUniform,
  type Object3D,
} from 'three';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';
import type { Corpo } from './comportamento';
import { mergulhar, type UniformesDoNado } from './nado';

const MODELO = `${import.meta.env.BASE_URL}modelo/tubarao.glb`;
/** Pele molhada: menos áspera que a do modelo original. */
const ASPEREZA_MOLHADA = 0.72;
const PARTES_DA_BOCA = ['gengiva', 'dentes'];

export class Tubarao {
  readonly raiz = new Group();
  private readonly nado = { uFase: { value: 0 }, uForca: { value: 1 }, uCurva: { value: 0 } } satisfies Record<
    string,
    IUniform
  >;

  constructor() {
    // Rumo, depois inclinação, depois rolagem.
    this.raiz.rotation.order = 'YXZ';
  }

  async carregar(uniformesDaCena: Omit<UniformesDoNado, keyof typeof this.nado>): Promise<void> {
    const { scene } = await new GLTFLoader().loadAsync(MODELO);
    scene.traverse((objeto) => this.preparar(objeto, { ...uniformesDaCena, ...this.nado }));
    this.raiz.add(scene);
  }

  acompanhar(corpo: Corpo): void {
    this.raiz.position.set(corpo.x, corpo.y, corpo.z);
    this.raiz.rotation.set(-corpo.inclinacao, corpo.rumo, corpo.rolagem);
    this.nado.uFase.value = corpo.fase;
    this.nado.uForca.value = corpo.forca;
    this.nado.uCurva.value = corpo.curva;
  }

  private preparar(objeto: Object3D, uniformes: UniformesDoNado): void {
    if (!(objeto instanceof Mesh) || !(objeto.material instanceof MeshStandardMaterial)) return;
    // O nado move os vértices no shader; a caixa original não vale mais.
    objeto.frustumCulled = false;
    if (objeto.material.roughnessMap) objeto.material.roughness = ASPEREZA_MOLHADA;
    mergulhar(objeto.material, uniformes, PARTES_DA_BOCA.includes(objeto.material.name) ? 0 : 1);
  }
}

/** Luz de cinema debaixo d'água: principal de cima, preenchimento azul e um contraluz. */
export function criarLuzes(): Object3D[] {
  const principal = new DirectionalLight(0xdff4ff, 3.4);
  principal.position.set(0.5, 3, 1.4);
  const contraluz = new DirectionalLight(0x6fc4ec, 2.2);
  contraluz.position.set(-1.5, 1.2, -3);
  const preenchimento = new HemisphereLight(0x8fd0ee, 0x0c3350, 1.9);
  return [principal, contraluz, preenchimento];
}
