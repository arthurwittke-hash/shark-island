# Shark Island no Windows

Versão de teste para Windows 10 e 11 de 64 bits.

| Parte | Situação |
|---|---|
| Abrir a pílula, clicar nela e sair | Testada em um PC, só com o mar |
| Tubarão e avisos do Claude Code | Escrita e montada. **Falta testar em um PC** |
| Controlar PC: abrir apps | Escrita. **Falta testar em um PC** |
| Controlar PC: ler, escrever e clicar | Em construção. Veja as etapas no [PLANO.md](../PLANO.md) |

## Montar no Windows

1. Instale o [Node](https://nodejs.org) (versão LTS) e o [Rust](https://rustup.rs). O instalador do Rust também
   oferece as ferramentas da Microsoft de que ele precisa: aceite.
2. Se quiser o tubarão, siga o passo 7 do [README](../README.md), trocando `./npm` por `npm.cmd`.
3. Abra o PowerShell na pasta do projeto e rode, um de cada vez:

```powershell
npm.cmd ci
```

```powershell
npm.cmd run app:windows
```

O resultado fica em `src-tauri\target\windows\Shark Island`. O que fazer com ele está no `LEIA-ME.txt` de dentro.

## Montar no GitHub

Cada pull request monta o app em um Windows do GitHub, abre, usa a pílula com mouse e teclado e tira fotos
([windows.yml](../.github/workflows/windows.yml)). Para pegar o resultado, com a sua conta do GitHub aberta:

1. Na página do projeto, clique em **Actions** e na execução mais recente de **Windows**.
2. Embaixo, em **Artifacts**, baixe **SharkIsland-Windows-x64**.

Nada é publicado sozinho: um Release continua sendo feito à mão.

## Montar no Mac

Precisa de duas ferramentas a mais:

- O alvo do Rust: `rustup target add x86_64-pc-windows-gnullvm`
- O [llvm-mingw](https://github.com/mstorsjo/llvm-mingw/releases) para macOS (`ucrt-macos-universal`), extraído em
  `.ferramentas/llvm-mingw`

Depois:

```bash
./npm run app:windows
```

Sai uma pasta e um `.zip`, em `src-tauri/target/windows`.

## O que muda em relação ao Mac

- O Controlar PC, por enquanto, só abre apps. A chave fica no Gerenciador de Credenciais do Windows, e não há
  permissão para ligar nem atalho de teclado. O resto está em [controlar-pc.md](controlar-pc.md).
- Não há notch: a pílula flutua no alto da tela principal, no meio.
- Os avisos do Claude Code chegam pelo `cmd` e pelo `curl` que já vêm no Windows, chamados pelo caminho completo.
- O app não tem certificado pago, então o Windows avisa que não o conhece.
- Só vale para o Claude Code instalado no próprio Windows, não para o de dentro do WSL.
