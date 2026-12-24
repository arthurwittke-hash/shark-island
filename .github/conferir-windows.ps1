# Abre o app montado, roda a demonstração, tira fotos da tela e confere o log.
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

$app = Start-Process $programa -PassThru
try {
  $limite = (Get-Date).AddSeconds(60)
  while (-not (Test-Path $conexao)) {
    if ($app.HasExited) { throw "O app fechou sozinho (código $($app.ExitCode))." }
    if ((Get-Date) -gt $limite) { throw 'O app não ficou pronto em 60 segundos.' }
    Start-Sleep -Milliseconds 500
  }
  Start-Sleep -Seconds 5
  Fotografar '1-parada'

  $demo = Start-Process node -ArgumentList "`"$Pasta/scripts/demo.mjs`"" -PassThru -NoNewWindow
  $null = $demo.Handle # Sem isto, o código de saída se perde.
  Start-Sleep -Seconds 6
  Fotografar '2-atividade'
  # A demonstração abre a pílula perto dos 24 segundos, por 5 segundos.
  Start-Sleep -Seconds 21
  Fotografar '3-aberta'
  if (-not $demo.WaitForExit(60000)) { throw 'A demonstração não terminou.' }
  if ($demo.ExitCode -ne 0) { throw 'A demonstração falhou.' }
  if ($app.HasExited) { throw "O app fechou durante a demonstração (código $($app.ExitCode))." }
}
finally {
  if (-not $app.HasExited) { Stop-Process -Id $app.Id }
  if (Test-Path $logs) { Get-Content "$logs/*.log" -Tail 40 }
}

# Sem o modelo 3D, a falta do tubarão é esperada.
$erros = Get-Content "$logs/*.log" | Select-String 'ERROR' | Where-Object { $_ -notmatch 'tubarão não carregou' }
if ($erros) { throw "O app registrou erros:`n$($erros -join "`n")" }
Write-Host 'O app abriu, recebeu os avisos e continuou aberto.'
