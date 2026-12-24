# Shark Island

Uma pílula preta que nasce do notch do MacBook, com um pedaço de oceano e um tubarão.

> **Versão alpha.** Funciona no Mac em que foi feita e ainda foi pouco testada em outros. Pode ter erros:
> não use com nada importante ou confidencial.

- **Mostra em português o que o Claude Code está fazendo**: lendo, editando, testando ou esperando por você.
- **Controlar PC**: você escreve um pedido, e o Gemini, no plano grátis, usa os apps do Mac para cumpri-lo.

![A pílula aberta, com o tubarão e as últimas ações do Claude Code](docs/imagens/pilula.webp)

## Antes de começar

- Um Mac com macOS 13 ou mais novo. Só foi testado em um MacBook com notch, chip M5 e macOS 27. Sem notch, a
  pílula flutua embaixo da barra de menus.
- Tem Windows 10 ou 11? Veja [docs/windows.md](docs/windows.md): é uma versão de teste, e o Controlar PC dela só abre apps.
- Uns 5 GB livres e uns 15 minutos, quase todos de espera.
- As duas partes são independentes: dá para usar só uma. A primeira precisa do
  [Claude Code](https://code.claude.com/docs). A segunda, de uma conta Google.

## Instalar

O app é montado no seu próprio Mac. Cada comando é colado no **Terminal**, seguido de Enter.

**1. Baixe o projeto.** Nesta página do GitHub, clique em **Code** e em **Download ZIP**. Depois, dê dois cliques no
arquivo baixado.

**2. Instale as ferramentas da Apple.** Se aparecer uma janela, clique em **Instalar** e espere terminar.
Se disser que já estão instaladas, siga em frente.

```bash
xcode-select --install
```

**3. Instale o Node.** Baixe a versão **LTS** em <https://nodejs.org> e abra o instalador.

**4. Instale o Rust.** Siga <https://rustup.rs> e aceite a opção padrão.

**5. Feche o Terminal e abra de novo.** Digite `cd`, um espaço, arraste a pasta do projeto para a janela e
aperte Enter.

**6. Baixe as peças do projeto.**

```bash
./npm ci
```

**7. Pegue o tubarão.** A licença do modelo 3D não deixa ele vir junto, então cada pessoa baixa o seu, de graça.
Se pular este passo, o app funciona do mesmo jeito, só com o mar.

1. Baixe o [Realistic Great White Shark](https://www.cgtrader.com/free-3d-models/animals/fish/realistic-great-white-shark-a61d0645-c771-4df4-870f-8e62db2f0438)
   no CGTrader.
2. Crie uma pasta `modelo-tubarao` dentro do projeto e ponha nela a pasta `GreatWhiteShark_3D_Model`.
3. Converta o modelo:

```bash
./npm run modelo
```

**8. Monte o app.** Na primeira vez leva alguns minutos.

```bash
./npm run app
```

**9. Abra a pasta do app** e arraste o **Shark Island** para **Aplicativos**.

```bash
open src-tauri/target/release/bundle/macos
```

**10. Abra o Shark Island** em Aplicativos. A pílula aparece no notch, e um ícone de barbatana, na barra de menus.

Para ver tudo funcionando com dados de mentira:

```bash
./npm run demo
```

## Ligar ao Claude Code

```bash
./npm run conectar
```

O comando guarda uma cópia de `~/.claude/settings.json` e acrescenta os avisos do Shark Island, sem mexer no resto.
Depois, abra uma **nova** sessão do Claude Code.

Os avisos vão só para o app, dentro do seu Mac. A pílula nunca mostra nem grava comandos completos,
conteúdo de arquivos ou senhas.

## Ligar o Controlar PC

![O campo do Controlar PC, com as opções Leve, Padrão e Árduo](docs/imagens/controlar-pc.webp)

> **No plano grátis, o Google pode usar o que você envia para melhorar os produtos dele, e pessoas podem ler.**
> Não use com assuntos confidenciais.

1. Crie uma chave grátis em <https://aistudio.google.com/apikey>. **Não ative a cobrança.**
2. Clique na pílula e em **Controlar PC**, ou aperte **Control + Option + S**.
3. Leia o aviso, clique em **Entendi**, cole a chave e aperte Enter. Ela fica nas Chaves do Mac.
4. Clique em **Abrir Ajustes** e ligue o **Shark Island** em Acessibilidade.
5. Volte à pílula, clique em **Já liguei** e peça, por exemplo: `abra o Editor de Texto e escreva oi`.

O que ele faz e o que não faz:

- **Pergunta Sim ou Não** antes de cliques como enviar, apagar, comprar ou publicar.
- **Parar** interrompe na hora. O que já foi feito não é desfeito.
- **Não lê nem preenche senhas** e bloqueia apps de banco, pagamento e investimento que reconhece pelo nome.
  Um app desconhecido pode escapar, então fique de olho.
- **Não mexe em sites.** No Safari, só usa o formulário de teste que vem com o app.

Todas as travas, modelos e limites: [docs/controlar-pc.md](docs/controlar-pc.md).

## Se algo der errado

| O que aparece | O que fazer |
|---|---|
| "Falta instalar o Node" ou "o Rust" | Refaça o passo 3 ou 4 e abra um Terminal novo |
| A pílula abre só com o mar, sem tubarão | Faça o passo 7 e monte o app de novo |
| "Falta a Acessibilidade", mesmo com ela ligada | Veja [Atualizar](#atualizar): o macOS esquece a permissão a cada versão nova |
| "O limite grátis acabou por agora" | Espere, ou escolha **Leve**. Os seus limites: <https://aistudio.google.com/rate-limit> |
| "O Gemini está ocupado" | Tente de novo em alguns minutos |
| A pílula não reage ao Claude Code | Abra uma sessão nova dele depois do `conectar` |

O registro do app fica em `~/Library/Logs/com.sharkisland.app`. Ele guarda o nome das ferramentas e os erros,
nunca o seu pedido nem a chave.

## Atualizar

1. No ícone da barra de menus, clique em **Sair**.
2. Baixe o projeto de novo, copie para ele a sua pasta `modelo-tubarao` e repita os passos 5 a 9 de
   [Instalar](#instalar).
3. Apague a permissão antiga. O Shark Island some da lista de Acessibilidade, e é assim mesmo:

```bash
tccutil reset Accessibility com.sharkisland.app
```

4. Abra o app, clique na pílula, em **Controlar PC** e em **Abrir Ajustes**. Só aí ele volta para a lista.
5. Ligue o **Shark Island**, volte à pílula e clique em **Já liguei**.

## Desinstalar

1. Desligue do Claude Code. Só os avisos do Shark Island são retirados:

```bash
./npm run desconectar
```

2. Na pílula, abra **Controlar PC**, clique em **Trocar chave** e em **Apagar chave**.
3. Clique em **Sair** no ícone da barra de menus e jogue o app no Lixo.
4. Apague também a chave em <https://aistudio.google.com/apikey>, se não for mais usá-la.

## Todos os comandos

| Comando | O que faz |
|---|---|
| `./npm run app` | Monta o app |
| `./npm run app:windows` | Monta a versão de teste para [Windows](docs/windows.md) |
| `./npm run modelo` | Converte o modelo do tubarão que você baixou |
| `./npm run demo` | Mostra todos os estados em sequência |
| `./npm run conectar` / `desconectar` | Liga e desliga os avisos do Claude Code |
| `./npm run cursor` | Mostra o cursor do tubarão passeando pela tela |
| `./npm run pergunta` | Ensaia o Parar e o Sim/Não, sem o Gemini |
| `./npm run formulario` | Preenche o formulário de teste no Safari, sem enviar e sem o Gemini |
| `./npm run test` | Roda os testes |
| `./npm run prints` | Tira os prints da interface. Antes, uma vez: `./npm exec playwright-core install chromium` |

`cursor`, `pergunta` e `formulario` precisam do app aberto.

## Para quem vai mexer no código

- `src/`: a interface, em TypeScript e Three.js.
- `src-tauri/src/`: o app, em Rust com Tauri. O que muda de um sistema para outro fica em `nativo/` (a janela) e em
  `sistema/` (o Controlar PC).
- [DECISOES.md](DECISOES.md) explica as escolhas, e [CREDITOS.md](CREDITOS.md), a origem do modelo do tubarão.
- O código usa a licença [MIT](LICENSE). O modelo 3D do tubarão e as imagens em que ele aparece têm outra licença.
