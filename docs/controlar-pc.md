# Controlar PC

Você escreve um pedido na pílula e o Gemini, no plano grátis, escolhe quais ferramentas do
app usar para cumpri-lo.

Este guia foi escrito para o Mac. O que muda no Windows está em [No Windows](#no-windows).

## Criar a chave sem ativar cobrança

1. Entre em <https://aistudio.google.com/apikey> com a sua conta Google (18 anos ou mais).
2. Aceite os termos. O Google cria um projeto e uma chave para quem é novo.
3. Se não aparecer nenhuma chave, clique em **Create API key**.
4. Copie a chave.
5. Não clique em **Set up billing**. Sem isso o projeto continua no plano grátis.

Se o Google pedir para verificar a conta, siga o aviso do próprio AI Studio.

## Primeira vez

1. Abra a pílula e clique em **Controlar PC**, ou use Control + Option + S.
2. Leia o aviso e clique em **Entendi**.
3. Cole a chave e aperte Enter. Ela só é guardada se o Google aceitar.
4. Clique em **Abrir Ajustes** e ligue **Shark Island** em Acessibilidade. Se ele não estiver na lista,
   clique em **+** e escolha o app.
5. Volte à pílula, clique em **Já liguei** e escreva o pedido.

O app ainda não tem um certificado da Apple. Por isso, a cada versão nova o macOS esquece a
permissão, mesmo que ela pareça ligada. Para limpar a antiga e ligar de novo:

```bash
tccutil reset Accessibility com.sharkisland.app
```

Ele também pode perguntar se o app ainda pode ler a chave.

## Enquanto ele trabalha

- A pílula mostra cada passo e o botão **Parar**. Parar vale na hora, mesmo com o Google ainda
  respondendo. O que já foi feito não é desfeito.
- Antes de um clique que pode ter consequência, ela pergunta **Sim ou Não** e mostra o nome do botão,
  o app e a janela.
- **Não** encerra o pedido ali mesmo. Dois minutos sem resposta valem como Não.
- Se algo der errado, o motivo aparece em cima do campo e o seu texto continua lá.
- Pausar pelo ícone da barra de menus também para o pedido.

## O cursor do tubarão

Antes de abrir um app, criar um documento, escrever ou clicar, o cursor azul vai até o lugar. Ele é só um
desenho: não mexe no seu mouse, e os seus cliques passam por ele. Quando o app não sabe a posição
(um app fora do Dock, por exemplo), o cursor espera perto da pílula.

## No Windows

| | Mac | Windows |
|---|---|---|
| Atalho | Control + Option + S | Ctrl + Alt + S |
| Permissão | Acessibilidade, nos Ajustes | Nenhuma |
| Chave | Chaves do Mac | Gerenciador de Credenciais |
| Escrever | No ponto do cursor | Só em campo vazio |
| App do pedido | O que está na frente ou o que o pedido abrir | Só o que o pedido abrir |
| Formulário de teste | Safari | Microsoft Edge |

- Comece o pedido pelo app: "abra o Bloco de Notas e escreva oi".
- Se o Bloco de Notas perguntar se salva o texto anterior, o pedido para e a decisão fica com você.
- Word e outros editores grandes podem não aceitar a escrita. O app avisa em vez de dizer que escreveu.
- Um app aberto como administrador não pode ser lido nem alterado.

## Modelo e limites

Embaixo do campo do pedido há três opções, e a sua escolha fica guardada:

| Opção | Modelo | Quando usar |
|---|---|---|
| Leve | `gemini-3.5-flash-lite` | Pedidos simples, ou quando o limite do padrão acabou |
| Padrão | `gemini-helium` | O dia a dia |
| Árduo | `gemini-helium`, pensando mais | Pedidos com várias etapas. É mais lento e gasta mais do limite |

- O Google não publica os números do limite grátis. Os seus estão em
  <https://aistudio.google.com/rate-limit>.
- Cada passo gasta uma pergunta. "Abra o Editor de Texto e escreva oi" gasta umas quatro.
- Ao bater o limite, a pílula avisa e para. Ela não troca de opção sozinha.
- A ferramenta pronta "Computer Use" do Gemini é paga e não é usada.

## O que sai do Mac

- O seu pedido, o nome dos apps abertos por ele e o resultado de cada ferramenta.
- O texto da janela, só se o modelo pedir para ler, só do app do pedido e com limite de tamanho.
- No plano grátis, o Google pode usar isso para melhorar os produtos dele, e pessoas podem ler.
- O app pede para o Google não guardar a conversa (`store: false`). Isso não muda o item acima.

## Travas no código

O modelo não consegue desligar nenhuma delas.

- **Só existem sete ferramentas**: abrir app, novo documento, escrever, ler a janela, clicar, abrir o
  formulário de teste e preencher um campo. Não há tecla Enter, comando de Terminal nem script.
- **Clicar pergunta por padrão.** Só passam direto números, botões como Cancelar, Voltar, Buscar e
  Negrito, e opções de marcar sem palavras como enviar, apagar, comprar ou publicar. A lista está em
  `travas.rs`.
- **A pergunta usa o nome lido na tela**, não o que o modelo diz que o botão faz.
- **Se o botão mudar de nome depois do Sim**, o clique é recusado. Com dois botões de mesmo nome, também.
- **Menus não são clicados.**
- **Apps bloqueados**: bancos, pagamentos, investimentos, senhas, terminais, programação,
  automação, Ajustes e o próprio Shark Island. A lista vai por nome, então um app desconhecido
  pode escapar.
- **Navegadores**: podem ser abertos, mas a página não é lida nem alterada. A única exceção é o formulário
  de teste do próprio app, no Safari ou no Edge, reconhecido pelo endereço exato.
- **Preencher não apaga**: só campos vazios são preenchidos, e o app confere o cursor antes e o texto depois.
- **Campos de senha** são pulados na leitura e recusados na escrita.
- **O que parece chave, código de 6 números ou cartão** é trocado por `[oculto]` antes de sair.
  Isso vale para o texto lido na janela, não para o que você escreve no pedido.
- **O app do pedido não muda** se você trocar de janela no meio.
- **Escrever não apaga**: se há texto selecionado, o cursor vai para o fim dele.
- **"Pronto" depende do que as ferramentas fizeram**, não do que o modelo diz.
- **No máximo 12 passos** por pedido.
- **A chave** fica nas Chaves do Mac ou no Gerenciador de Credenciais do Windows. O log guarda só o nome da ferramenta e se deu certo.

## Onde fica cada parte

| Pasta | O que tem |
|---|---|
| `src-tauri/src/agente/motor.rs` | O contrato com o modelo. Claude ou Gemini pago entram aqui |
| `src-tauri/src/agente/gemini.rs` | O motor atual |
| `src-tauri/src/agente/` | Ferramentas, travas e o ciclo do pedido |
| `src-tauri/src/sistema/mod.rs` | O que o agente precisa do computador |
| `src-tauri/src/sistema/mac/` | Só macOS |
| `src-tauri/src/sistema/win/` | Só Windows |

## Regras do Google

Cada pessoa usa a própria chave e responde pelo uso dela.

- Os termos da Gemini API são para uso profissional, não para o consumidor final.
- Para oferecer o app a pessoas na União Europeia, Suíça ou Reino Unido, o Google exige o plano pago.
