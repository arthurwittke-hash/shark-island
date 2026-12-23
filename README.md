# Shark Island

Uma pílula preta que nasce do notch, mostra em português o que o Claude Code está
fazendo e guarda um pedaço de oceano com um tubarão.

| Comando | O que faz |
|---|---|
| `./npm run app` | Monta o app em `src-tauri/target/release/bundle/macos/Shark Island.app` |
| `./npm run demo` | Abre o app e mostra todos os estados em sequência |
| `./npm run sessao` | Abre no Terminal a sessão do Claude Code que atende os pedidos da pílula |
| `./npm run conectar` | Faz backup de `~/.claude/settings.json` e acrescenta os hooks |
| `./npm run desconectar` | Remove só os hooks do Shark Island |
| `./npm run test` | Roda os testes da interface e do app nativo |
| `./npm run prints` | Tira os prints da interface em `prints/` |
| `./npm run modelo` | Refaz o GLB a partir de `modelo-tubarao/` |

**Control + Option + S** abre a pílula com o campo de texto. Enter envia, Esc fecha.
Como os pedidos funcionam e quais são as travas: [docs/comandos.md](docs/comandos.md).

Use `./npm`, com ponto e barra: ele usa o Node e o Rust guardados em `.ferramentas/`,
sem instalar nada no Mac.

Decisões em [DECISOES.md](DECISOES.md), plano em [PLANO.md](PLANO.md) e origem do modelo
em [CREDITOS.md](CREDITOS.md).
