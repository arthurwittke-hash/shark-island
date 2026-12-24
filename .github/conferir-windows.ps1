# Abre o app montado, usa a pílula com mouse e teclado, tira fotos da tela e confere o log.
# Feito para o Windows do GitHub: ele fotografa a tela inteira.
param(
  [Parameter(Mandatory)] [string] $Pasta,
  [Parameter(Mandatory)] [string] $Fotos
)

$ErrorActionPreference = 'Stop'
$Pasta = (Resolve-Path $Pasta).Path
$programa = Join-Path $Pasta 'Shark Island.exe'
$conexao = Join-Path $env:APPDATA 'com.sharkisland.app/conexao.curl'
$logs = Join-Path $env:LOCALAPPDATA 'com.sharkisland.app/logs'
New-Item -ItemType Directory -Force $Fotos | Out-Null
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type -Namespace Teste -Name Janela -MemberDefinition @'
[DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
[DllImport("user32.dll")] public static extern void mouse_event(uint acao, uint x, uint y, uint dados, IntPtr extra);
[DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
[DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr janela, out uint processo);
'@

# A partir do centro e do topo da pílula, com a tela em 100%.
function Clicar([int] $doCentro, [int] $doTopo) {
  $meio = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds.Width / 2
  $margem = 6
  [Teste.Janela]::SetCursorPos($meio + $doCentro, $margem + $doTopo) | Out-Null
  Start-Sleep -Milliseconds 700 # A pílula leva um instante para notar o mouse.
  [Teste.Janela]::mouse_event(2, 0, 0, 0, [IntPtr]::Zero)
  [Teste.Janela]::mouse_event(4, 0, 0, 0, [IntPtr]::Zero)
  Start-Sleep -Seconds 1
}

function Digitar([string] $teclas) {
  [System.Windows.Forms.SendKeys]::SendWait($teclas)
  Start-Sleep -Seconds 1
}

function DonoDoTeclado {
  $dono = [uint32] 0
  [Teste.Janela]::GetWindowThreadProcessId([Teste.Janela]::GetForegroundWindow(), [ref] $dono) | Out-Null
  $dono
}

# Anota a falha e segue, para uma rodada só mostrar todas.
$falhas = [System.Collections.Generic.List[string]]::new()
function Exigir([bool] $certo, [string] $falha) {
  if ($certo) { return }
  $dono = Get-Process -Id (DonoDoTeclado) -ErrorAction SilentlyContinue
  $falhas.Add("$falha O teclado está com: $($dono.ProcessName).")
  Fotografar "falha-$($falhas.Count)"
}

function Fotografar([string] $nome) {
  $tela = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
  $foto = [System.Drawing.Bitmap]::new($tela.Width, $tela.Height)
  $lapis = [System.Drawing.Graphics]::FromImage($foto)
  $lapis.CopyFromScreen($tela.Location, [System.Drawing.Point]::Empty, $tela.Size)
  $foto.Save((Join-Path (Resolve-Path $Fotos).Path "$nome.png"))
  $lapis.Dispose()
  $foto.Dispose()
}

# O Windows de casa pode não ter esta DLL. A do GitHub tem, e esconderia o problema.
$conteudo = [Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes($programa))
if ($conteudo -match 'VCRUNTIME140') { throw 'O app depende do Visual C++, que falta em muitos PCs.' }

$env:SHARK_ISLAND_DEPURAR = '1' # Conta no log o vaivém do mouse e do teclado.
$app = Start-Process $programa -PassThru
try {
  $limite = (Get-Date).AddSeconds(60)
  while (-not (Test-Path $conexao)) {
    if ($app.HasExited) { throw "O app fechou sozinho (código $($app.ExitCode))." }
    if ((Get-Date) -gt $limite) { throw 'O app não ficou pronto em 60 segundos.' }
    Start-Sleep -Milliseconds 500
  }
  Start-Sleep -Seconds 5
  # Na primeira vez, o aviso de privacidade se abre sozinho, sem pegar o teclado.
  Fotografar '1-aviso'
  Exigir ((DonoDoTeclado) -ne $app.Id) 'A pílula pegou o teclado sem ninguém clicar.'
  Clicar -209 164 # Entendi
  Exigir ((DonoDoTeclado) -eq $app.Id) 'A pílula não recebeu o teclado para a chave.'
  Digitar 'chave-de-mentira-para-teste'
  Fotografar '2-chave'
  Digitar '{ENTER}'
  Start-Sleep -Seconds 6
  Fotografar '3-chave-recusada'
  Digitar '{ESC}'
  Exigir ((DonoDoTeclado) -ne $app.Id) 'A pílula não devolveu o teclado.'

  node (Join-Path $PSScriptRoot '../scripts/pergunta.mjs')
  Start-Sleep -Seconds 2
  Fotografar '4-parar'
  Start-Sleep -Seconds 4
  Fotografar '5-pergunta'
  Clicar -122 118 # Não
  Fotografar '6-disse-nao'
  [Teste.Janela]::SetCursorPos(5, 500) | Out-Null
  Start-Sleep -Seconds 10
  Fotografar '7-parada'

  Digitar '^%s' # O atalho, com a pílula recolhida.
  Exigir ((DonoDoTeclado) -eq $app.Id) 'O atalho não levou o teclado para a pílula.'
  Fotografar '8-atalho'
  Digitar '{ESC}'
  Exigir ((DonoDoTeclado) -ne $app.Id) 'A pílula não devolveu o teclado depois do atalho.'

  node (Join-Path $PSScriptRoot '../scripts/cursor.mjs')
  Start-Sleep -Milliseconds 1500
  Fotografar '9-cursor'
  Exigir ((DonoDoTeclado) -ne $app.Id) 'O cursor do tubarão pegou o teclado.'
  Start-Sleep -Seconds 6

  node (Join-Path $PSScriptRoot '../scripts/formulario.mjs')
  $limite = (Get-Date).AddSeconds(90)
  do {
    Start-Sleep -Seconds 1
    $preenchidos = @(Get-Content "$logs/*.log" | Select-String 'preencher_campo: feito').Count
    if ($preenchidos -eq 1) { Fotografar '10-preenchendo' }
    $parou = Get-Content "$logs/*.log" | Select-String 'ensaio do formulário parou'
  } until ($preenchidos -ge 3 -or $parou -or (Get-Date) -gt $limite)
  Start-Sleep -Seconds 1
  Fotografar '11-formulario'
  Exigir ($preenchidos -eq 3) "O formulário parou com $preenchidos de 3 campos."
  Get-Process msedge -ErrorAction SilentlyContinue | Stop-Process -ErrorAction SilentlyContinue
  Start-Sleep -Seconds 8

  $demo = Start-Process node -ArgumentList "`"$Pasta/scripts/demo.mjs`"" -PassThru -NoNewWindow
  $null = $demo.Handle # Sem isto, o código de saída se perde.
  Start-Sleep -Seconds 6
  Fotografar '12-atividade'
  # A demonstração abre a pílula perto dos 24 segundos, por 5 segundos.
  Start-Sleep -Seconds 21
  Fotografar '13-aberta'
  if (-not $demo.WaitForExit(60000)) { throw 'A demonstração não terminou.' }
  if ($demo.ExitCode -ne 0) { throw 'A demonstração falhou.' }
  if ($app.HasExited) { throw "O app fechou durante a demonstração (código $($app.ExitCode))." }
}
finally {
  if (-not $app.HasExited) { Stop-Process -Id $app.Id }
  if (Test-Path $logs) { Get-Content "$logs/*.log" -Tail 200 }
}

# Sem o modelo 3D, a falta do tubarão é esperada.
$erros = Get-Content "$logs/*.log" | Select-String 'ERROR' | Where-Object { $_ -notmatch 'tubarão não carregou' }
if ($erros) { throw "O app registrou erros:`n$($erros -join "`n")" }
if (-not (Get-Content "$logs/*.log" | Select-String 'pergunta 1: Err\(Negado\)')) { $falhas.Add('O Não não foi entendido.') }
if ($falhas) { throw ($falhas -join "`n") }
Write-Host 'O app abriu, recebeu os avisos e continuou aberto.'
