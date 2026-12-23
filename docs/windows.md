# Shark Island no Windows

Versão de teste para Windows 10 e 11 de 64 bits.

| Parte | Situação |
|---|---|
| Pílula, tubarão, avisos do Claude Code e ícone perto do relógio | Escrita e montada. **Falta testar num PC** |
| Controlar PC | Ainda não existe. O botão fica escondido |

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

- Não há notch: a pílula flutua no alto da tela principal, no meio.
- Os avisos do Claude Code chegam pelo `cmd` e pelo `curl` que já vêm no Windows, chamados pelo caminho completo.
- O app não tem certificado pago, então o Windows avisa que não o conhece.
- Só vale para o Claude Code instalado no próprio Windows, não para o de dentro do WSL.
