# Shark Island

Uma pílula preta que nasce do notch, mostra em português o que o Claude Code está
fazendo e guarda um pedaço de oceano com um tubarão.

| Comando | O que faz |
|---|---|
| `./npm run app` | Monta o app em `src-tauri/target/release/bundle/macos/Shark Island.app` |
| `./npm run demo` | Abre o app e mostra todos os estados em sequência |
| `./npm run cursor` | Com o app aberto, mostra o cursor do tubarão passeando pela tela |
| `./npm run pergunta` | Com o app aberto, ensaia o Parar e o Sim/Não sem usar o Gemini |
| `./npm run formulario` | Com o app aberto, preenche o formulário de teste no Safari, sem enviar e sem usar o Gemini |
| `./npm run conectar` | Faz backup de `~/.claude/settings.json` e acrescenta os hooks |
| `./npm run desconectar` | Remove só os hooks do Shark Island |
| `./npm run test` | Roda os testes da interface e do app nativo |
| `./npm run prints` | Tira os prints da interface em `prints/` |
| `./npm run modelo` | Refaz o GLB a partir de `modelo-tubarao/` |

O botão **Controlar PC**, ou Control + Option + S, abre um campo para pedir algo ao Mac.
Enter envia, Esc fecha. Chave, privacidade e travas: [docs/controlar-pc.md](docs/controlar-pc.md).

Use `./npm`, com ponto e barra: ele usa o Node e o Rust guardados em `.ferramentas/`,
sem instalar nada no Mac.

Decisões em [DECISOES.md](DECISOES.md), plano em [PLANO.md](PLANO.md) e origem do modelo
em [CREDITOS.md](CREDITOS.md).
