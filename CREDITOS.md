# Créditos

## Modelo 3D do tubarão

| | |
|---|---|
| Nome | Realistic Great White Shark (`GreatWhiteShark_3D_Model`) |
| Link | https://www.cgtrader.com/free-3d-models/animals/fish/realistic-great-white-shark-a61d0645-c771-4df4-870f-8e62db2f0438 |
| Autor | Provavelmente **Mistfire3D** (a confirmar na página) |
| Licença | Provavelmente **Royalty Free, No AI** do CGTrader (a confirmar na página) |

**Grau de certeza.** A pasta `modelo-tubarao` não traz autor nem licença. A origem foi
deduzida: formatos, as três peles (preta, cinza, branca), as versões normal e com
cicatrizes e os tamanhos das texturas batem com esse anúncio. A página não abriu para
leitura automática. A licença veio do resumo de um buscador, e o autor, de um modelo
irmão no mesmo site. Confira os dois antes de distribuir o app.

**O que isso pede, se confirmado.**
- Usar dentro do app é permitido; redistribuir o modelo, não.
- O modelo não está neste repositório, nem a versão convertida (`public/modelo/tubarao.glb`).
  Cada pessoa baixa o seu: veja [README.md](README.md). Não envie esses arquivos para cá.
- O modelo não pode ser usado para treinar IA.

**O que foi alterado** (`scripts/preparar-modelo.mjs`): conversão para GLB, olhos
simplificados, texturas reduzidas para WebP e mandíbula girada para fechar parte da boca.
O nado é próprio, feito em shader.

## Código

O código do Shark Island usa a licença [MIT](LICENSE). Ela não vale para o modelo do
tubarão nem para as imagens em que ele aparece (`docs/imagens/`).

Three.js, Tauri e plugins, tauri-nspanel, tiny_http, glTF Transform, meshoptimizer, sharp,
Vite, Vitest e Playwright, cada um com a sua licença de código aberto.

O ícone do app, os ícones da interface e os shaders da água são próprios.
