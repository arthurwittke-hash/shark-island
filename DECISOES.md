# Decisões

- **Node e Rust ficam em `.ferramentas/`.** O Mac não tinha nenhum dos dois e o pedido era mexer só nesta pasta. O atalho `./npm` usa essa cópia.
- **O pedido dispensa aprovações**, então as escolhas foram tomadas direto e anotadas aqui.

## Etapa 1

- **Janela fixa de 640×420, transparente.** Só o recorte da pílula se move. Redimensionar a janela a cada quadro faria a borda tremer.
- **Cliques passam para baixo** porque a janela ignora o mouse, a menos que o cursor esteja sobre a parte preta.
- **Com dois monitores, a pílula fica na tela que tem notch.** Sem nenhuma com notch, vai para a principal.
- **Pausar recolhe a pílula para dentro do notch.** "Mostrar" traz de volta e já abre.
- **Aberta, ela fecha 2,5 s depois que o mouse sai**, ou 9 s se o mouse nem passar por ela.

## Etapa 2

- **O hook é um comando `curl` assíncrono**, não um hook `http`: só os de comando aceitam `async`.
- **Porta e token mudam a cada abertura** e ficam em `~/Library/Application Support/com.sharkisland.app/conexao.curl` (só o dono lê). O arquivo some ao sair, e é assim que o hook sabe que o app está fechado.
- **O token nunca aparece no `settings.json`** nem na lista de processos.
- **A tradução acontece no Rust.** O evento bruto não chega à interface nem ao log. Só saem frase, nome do arquivo e nome da pasta do projeto.
- **Desconectar retira só os nossos hooks**, em vez de restaurar o backup. Assim não se perde o que você mudou depois.
- **"Preciso de você" tem prioridade** sobre o trabalho de outras sessões.
- **O aviso de ociosidade do Claude Code é ignorado**: "Terminei" já diz isso, e insistir seria chato.

## Etapa 3

- **Um canvas de tamanho fixo, desenhado só no recorte da pílula.** Assim a água acompanha a mola sem recriar buffers.
- **A faixa da câmera é "ar" preto; a água começa logo abaixo dela.** Em repouso não há esse espaço, então a água aparece dos dois lados e se apaga antes da câmera.
- **"Reduzir movimento"**: a pílula muda sem mola e o mar vira uma imagem parada, redesenhada só quando algo muda.

## Etapa 4

- **Pele cinza, versão sem cicatrizes.** É a mais reconhecível num espaço tão pequeno.
- **O modelo não tem esqueleto nem animação.** O nado é uma onda no shader: quase nada na cabeça, forte na cauda. Cada fatia gira junto com a coluna, então a pele não estica.
- **A boca vinha escancarada.** A conversão fecha parte da mandíbula. O original não muda.
- **O GLB não usa compressão Draco nem Meshopt.** Elas exigiriam afrouxar a segurança da página (WebAssembly). Com malha quantizada e WebP, 289 MB viraram cerca de 600 KB.
- **O tubarão some na cor exata da água atrás dele**, não numa névoa de cor única.
- **Em repouso ele cruza por trás da câmera** e aparece de um lado e do outro.
- **Sem ações no histórico, a pílula aberta é só mar**, sem espaço preto vazio.

## Conferência final

- **A demo abre a pílula pela rota local `/abrir`**, com o mesmo token. Ela só faz o que o clique faz, e é ignorada se o app estiver pausado.
- **Em repouso o laço dorme entre os quadros**, em vez de acordar a cada quadro da tela.
- **Na volta do "Terminei" o tubarão passa mais perto**, porque no fundo ele perdia a luz.

## Escrever na pílula

- **O atalho é Control + Option + S.** Nenhum atalho ativo do macOS usa essa combinação.
- **A pílula só recebe o teclado enquanto você escreve.** O app em que você estava continua na frente e recebe o teclado de volta ao enviar ou fechar.

## Controlar PC, etapa 1

Substitui a primeira ideia, de mandar os pedidos a uma sessão do Claude Code. Detalhes em [docs/controlar-pc.md](docs/controlar-pc.md).

- **Modelo `gemini-helium`**, o mais capaz do plano grátis, com raciocínio baixo para responder rápido.
- **O clique ficou para a etapa 2**, junto com o Sim/Não. Um clique pode enviar ou apagar, e a trava precisa existir antes.
- **Escrever usa a Acessibilidade, não teclas simuladas.** Assim nenhum Enter é apertado por acidente.
- **"Novo documento" aciona o menu pelo atalho Command + N**, que funciona em qualquer idioma.
- **Nome de app só vale se for exato.** Para nomes parecidos o app sugere, em vez de adivinhar.
- **O app se declara em português.** Sem isso o macOS não reconhece "Editor de Texto".
- **O aviso de privacidade é exigido no Rust**, não só na tela.
- **A assinatura continua simples.** Afrouxar a identidade do app evitaria pedir a permissão de novo, mas deixaria outro programa se passar por ele.

## Cursor do tubarão, demonstração

- **Janela própria sobre a tela toda**, que ignora o mouse e nunca recebe o teclado. Ela só existe na tela durante o passeio, então não gasta bateria parada.
- **O emoji 🦈 aqui é um pedido explícito**, apesar da regra de não usar emoji no resto da interface.
- **A mola é calculada pelo tempo**, para o movimento sempre terminar entre 250 e 450 ms.
- **Com "Reduzir movimento"**, o cursor esmaece num ponto e aparece no outro, sem curva nem encolher.
- **Nas ações reais**, ele aponta para o ícone no Dock ao abrir um app, para o menu que tem "Novo" e para o campo onde vai escrever. Sem a posição, espera perto da pílula.
- **A ação só vem 750 ms depois**, tempo de o cursor chegar. As travas são conferidas antes de ele se mexer.
- **Ler a janela não move o cursor**: nada muda no Mac.

## Controlar PC, etapa 2

- **Na dúvida, pergunta.** Uma lista só de palavras perigosas deixaria passar um botão sem nome ou em outra língua. Por isso a lista é a dos cliques livres, e ela é curta.
- **Um Não encerra o pedido.** Se o modelo ficasse sabendo, poderia tentar o mesmo por outro caminho.
- **Sim e Não têm o mesmo destaque** e só aceitam clique depois de 0,6 segundo, para um clique que já vinha a caminho não virar um Sim.
- **Clicar usa a Acessibilidade, não o mouse.** O seu mouse não se mexe.
- **Erro sem certeza não vira "não cliquei".** O macOS às vezes devolve erro num clique que valeu. O app avisa que não confirmou e pede ao modelo para não repetir.
- **O motivo de uma falha vem do app**, não da explicação do modelo.
- **As ações do Claude Code não cobrem o andamento**, para o botão Parar nunca sumir. Só um "Preciso de você" aparece por cima, com o Parar ainda ali.

## Leve, Padrão e Árduo

- **Árduo usa o mesmo modelo do Padrão, com raciocínio alto.** Os modelos mais fortes do Google são pagos.
- **O app não muda de opção sozinho** quando o limite acaba. Quem escolhe é a pessoa.

## Etapa 3: formulário de teste

- O formulário é servido pelo próprio app, só nesta máquina, sem nada de fora. O botão Enviar apenas mostra um aviso na página.
- No Safari, o app só enxerga o conteúdo dessa página (endereço exato). Outras páginas, a barra de endereço e os demais navegadores continuam bloqueados.
- Os campos são preenchidos pelo nome, sem apertar teclas, e só quando estão vazios.
- O Safari só escreve onde o cursor está e responde "certo" mesmo sem escrever. Por isso o app põe o cursor no campo, confere, escreve e lê o campo de volta.
- Se o formulário já está na frente, o app não o abre de novo: o Safari recarregaria a página. Se ela recarregar mesmo assim, o campo é procurado outra vez.
- `./npm run formulario` faz o preenchimento sem o Gemini, para testar sem gastar o limite grátis.

## Etapa 4: instalação por outras pessoas

- Cada pessoa monta o app no próprio Mac. Sem um certificado pago da Apple, um app pronto e baixado seria barrado pelo macOS.
- O `./npm` usa a pasta `.ferramentas/` quando ela existe. Sem ela, usa o Node e o Rust instalados no Mac.
- Licença **MIT** para o código. O modelo do tubarão fica de fora: a licença dele é outra.

## Windows, parte 1

- **Primeiro a pílula, depois o Controlar PC.** Ler e clicar em outros apps usa funções bem diferentes no Windows. O botão fica escondido até existir.
- **O que muda entre os sistemas fica em `nativo/mac` e `nativo/win`**, com as mesmas funções. O resto do código é um só.
- **O mouse é consultado 20 vezes por segundo.** Um gancho global poderia atrasar o mouse de todos os apps.
- **Uma pasta em .zip, sem instalador.** É o mais simples para testar e para remover.

## Repositório público

- **O modelo do tubarão fica fora do repositório e do histórico.** A licença permite usar no app, não distribuir o arquivo. Sem ele, o app mostra só o mar.

## Windows, parte 2

- **O GitHub monta e abre o app em um Windows limpo a cada pull request.** Quem escreve o código nem sempre tem um PC.
- **O resultado fica só na página da execução.** Ele não vira Release sozinho, para o dono testar antes.
- **O app não pode depender do Visual C++**, que falta em muitos PCs. A montagem falha se isso acontecer.
- **Os apps vêm da lista do Menu Iniciar**, que junta os da Loja e os comuns. Páginas, manuais e atalhos que não
  dizem qual programa abrem ficam de fora: as travas não teriam como saber o que seria aberto.
- **As travas olham também o programa por trás do atalho.** O nome muda com o idioma, `cmd.exe` não.
- **"Está aberto" só depois de ver a janela.** O Windows aceitar o pedido não prova que o app abriu.
- **A chave fica só no computador** (`CRED_PERSIST_LOCAL_MACHINE`): não segue a conta para outros.
- **Lê, escreve e clica pela Automação da Interface**, a mesma que os leitores de tela usam. O mouse e o teclado da
  pessoa não se mexem, e o app não pede administrador.
- **Só escreve em campo vazio.** No Windows, muitos campos só aceitam trocar o texto inteiro. Escrever no meio de um
  documento poderia apagar o que já estava lá.
- **O Windows não age no app que já estava aberto.** O pedido precisa dizer qual app abrir, para as travas sempre
  saberem que programa é.
- **"Novo" é achado pelo Ctrl+N do menu ou pelo botão + das abas**, porque o nome muda com o idioma.
- **Janelas de comandos são recusadas pelo tipo da janela**, além do nome do app.
- **O formulário abre no Edge**, que vem no Windows. As outras páginas dele nem são percorridas.
- **Site instalado como app conta como navegador**: por trás do atalho há o `msedge_proxy` ou o `chrome_proxy`.
- **O cursor não aponta para o ícone na barra de tarefas** ao abrir um app: o Windows não conta onde ele está. Nessa hora
  ele espera perto da pílula.
