# Shark Island: regras para o Claude

Pílula no notch do MacBook (Tauri, Rust, TypeScript e Three.js). Também há uma versão de teste para Windows.
Leia o [README.md](README.md) e o [DECISOES.md](DECISOES.md) antes de mudar algo. Fale com o dono em português do Brasil.

## Como trabalhar

- **Uma etapa por vez.** No fim de cada uma, pare, diga como testar e espere o dono confirmar que funcionou.
  Não comece a seguinte sem o ok dele.
- **Trabalhe em uma branch e abra um pull request.** Não envie direto para o `main` nem faça o merge sozinho:
  o `main` é o que outras pessoas baixam para testar.
- **Diga o que não foi testado.** Passar nos testes não é o mesmo que funcionar no Mac ou no Windows dele.

## Nunca

- **Commitar o modelo do tubarão** (`modelo-tubarao/`, `public/modelo/`, qualquer `.glb` ou `.obj` dele). A licença
  não permite redistribuir. Veja [CREDITOS.md](CREDITOS.md). Sem ele o app mostra só o mar, e isso é esperado.
- **Publicar um app montado com o modelo**: ele vai dentro do binário. Um Release só pode sair de uma cópia limpa.
- **Gravar no repositório chaves, tokens ou dados pessoais.** O repositório é público.
- **Afrouxar as travas do Controlar PC** ([docs/controlar-pc.md](docs/controlar-pc.md)) sem o dono pedir.
- **Mostrar ou registrar comandos completos, conteúdo de arquivos ou senhas** na pílula e no log.

## Testar

```bash
npm ci
npm run teste       # testes da interface e dos hooks
npm run web:build   # confere os tipos e monta a interface
```

O app em Rust só compila no macOS ou no Windows. Em uma sessão na nuvem (Linux), rode os comandos acima e
avise que o Rust não foi compilado nem testado. No Mac do dono, use `./npm` no lugar de `npm`, e
`./npm run test` roda também os testes do Rust.

## Windows

A parte 1 (a pílula) foi testada em um PC e aprovada. A parte 2, o Controlar PC no Windows, segue as etapas do
[PLANO.md](PLANO.md). Todas estão escritas; as etapas 3, 4 e 5 ainda esperam o teste em um PC.
