# Plano do Shark Island

## O que a pesquisa mostrou (dezembro de 2026)

- **Tauri 2.13** e **tauri-nspanel 2.1.1** (agora no crates.io). O painel é criado por `PanelBuilder` + `tauri_panel!`.
- Para ficar sobre apps em tela cheia: estilo `nonactivating_panel`, `full_screen_auxiliary` e `can_join_all_spaces`.
- **Notch**: `NSScreen.safeAreaInsets` dá a altura; `auxiliaryTopLeftArea/RightArea` dão a largura.
- **Three.js 0.188**: o fog padrão é aplicado depois do tone mapping, então a névoa será própria para casar com a água.
- **Hooks do Claude Code**: `async: true` só existe em hooks do tipo `command` (não em `http`). `PermissionRequest` avisa na hora; `Notification` só depois de 6 s. Existe `Interrupt` para quando se aperta Esc.
- **Modelo**: 12 mil vértices, com UV e texturas 4K, sem esqueleto e sem animação. O nado será criado por nós.

## Partes

| Parte | Onde | Faz o quê |
|---|---|---|
| Painel | `src-tauri/src` | Janela, notch, mouse, bandeja, energia |
| Tradução | `src-tauri/src/tradutor` | Evento bruto vira frase segura. O bruto morre aqui |
| Estado | `src/estado` | Decide tamanho e humor. Funções puras, testadas |
| Pílula | `src/pilula` | Forma, mola e textos |
| Oceano | `src/oceano` | Água, partículas, tubarão e nado |

## Etapas

1. Pílula nativa com três estados.
2. Servidor local, tradução, conectar, desconectar e demo.
3. Água.
4. Tubarão.
5. Conferência: testes, `.app`, prints e correções.

## Windows, parte 2: Controlar PC

As etapas 1 e 2 tiveram, cada uma, o seu pull request. As etapas 3, 4 e 5 foram feitas juntas, a pedido do
dono, com um teste só no fim.

| Etapa | O que fica pronto |
|---|---|
| 1 | O GitHub monta, abre e fotografa a versão Windows |
| 2 | Botão, aviso, chave no Gerenciador de Credenciais, Parar e abrir apps |
| 3 | Ler a janela e escrever, só em campo vazio |
| 4 | Clicar, com Sim ou Não antes |
| 5 | Cursor do tubarão, atalho de teclado e formulário de teste no Edge |

- **Lê e clica pela Automação da Interface do Windows (UI Automation)**, sem simular mouse nem teclado.
- **As travas do Mac valem iguais.** Entram na lista de bloqueados: PowerShell, Prompt de Comando, Terminal,
  Configurações, Editor do Registro, Gerenciador de Tarefas e Explorador de Arquivos.
