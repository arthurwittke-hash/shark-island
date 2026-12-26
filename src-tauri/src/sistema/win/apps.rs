//! Encontra e abre apps pela lista do Menu Iniciar, que junta os da Loja e os comuns.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use windows::core::{w, HSTRING, PCWSTR, PWSTR};
use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND, LPARAM, RECT};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
use windows::Win32::Storage::EnhancedStorage::PKEY_Link_TargetParsingPath;
use windows::Win32::Storage::Packaging::Appx::GetApplicationUserModelId;
use windows::Win32::System::Com::{
    CoInitializeEx, CoTaskMemFree, CoUninitialize, COINIT_APARTMENTTHREADED,
};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::Shell::{
    BHID_EnumItems, FOLDERID_AppsFolder, IEnumShellItems, IShellItem, IShellItem2,
    SHCreateItemFromParsingName, SHGetKnownFolderItem, ShellExecuteExW, ShellExecuteW,
    KF_FLAG_DEFAULT, SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SHELLEXECUTEINFOW, SIGDN,
    SIGDN_NORMALDISPLAY, SIGDN_PARENTRELATIVEPARSING,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumChildWindows, EnumWindows, GetClassNameW, GetWindowLongPtrW, GetWindowRect,
    GetWindowThreadProcessId, IsWindowVisible, SetForegroundWindow, GWL_EXSTYLE, SW_SHOWNORMAL,
    WS_EX_TOOLWINDOW,
};

use crate::freio::Freio;
use crate::sistema::{App, Instalado};
use crate::texto::{contem_palavras, normalizar};

const PRAZO_PARA_ACHAR: Duration = Duration::from_secs(15);
const PRAZO_PARA_ABRIR: Duration = Duration::from_secs(20);
/// Até aqui, só vale uma janela nova. Depois, o app pode ter voltado para a que já tinha.
const ESPERA_POR_JANELA_NOVA: Duration = Duration::from_secs(4);
const ENTRE_OLHADAS: Duration = Duration::from_millis(200);
const MAXIMO_DE_SUGESTOES: usize = 5;
const MAXIMO_DO_CAMINHO: usize = 1024;
/// Os apps da Loja moram dentro de uma janela destas, que pertence ao Windows.
const MOLDURA_DA_LOJA: &str = "ApplicationFrameWindow";
/// O `ShellExecute` devolve um número acima deste quando dá certo.
const ULTIMO_ERRO: isize = 32;

/// O mesmo app muda de nome com o idioma do Windows.
const OUTROS_NOMES: &[&[&str]] = &[
    &["bloco de notas", "notepad"],
    &["calculadora", "calculator"],
    &["fotos", "photos"],
    &["relogio", "clock"],
    &["ferramenta de captura", "snipping tool"],
    &["notas autoadesivas", "sticky notes"],
];

struct Candidato {
    nome: String,
    /// Como o Windows chama o app, e o que basta para abri-lo.
    codigo: String,
    /// O programa por trás do atalho. Os apps da Loja não têm.
    programa: Option<PathBuf>,
}

impl Candidato {
    fn da_loja(&self) -> bool {
        self.codigo.contains('!')
    }

    /// O Menu Iniciar também guarda páginas, manuais e atalhos sem dono: esses ficam de fora,
    /// porque as travas não teriam como saber o que seria aberto.
    fn eh_app(&self) -> bool {
        match &self.programa {
            Some(programa) => programa
                .extension()
                .is_some_and(|tipo| tipo.eq_ignore_ascii_case("exe")),
            None => self.da_loja(),
        }
    }

    fn arquivo(&self) -> String {
        let nome = self.programa.as_deref().and_then(Path::file_stem);
        nome.unwrap_or_default().to_string_lossy().into_owned()
    }

    fn atende(&self, procurados: &[String]) -> bool {
        [normalizar(&self.nome), normalizar(&self.arquivo())]
            .iter()
            .any(|nome| procurados.contains(nome))
    }

    /// O identificador leva o programa junto: um atalho com outro nome não escapa das travas.
    fn instalado(self) -> Instalado {
        Instalado {
            identificador: format!("{} {}", self.codigo, self.arquivo()),
            nome: self.nome,
            caminho: self.codigo,
        }
    }
}

pub fn achar(nome: &str, freio: &Freio) -> Result<Instalado, String> {
    let procurado = normalizar(nome);
    if procurado.is_empty() {
        return Err("Diga o nome do app.".into());
    }
    let candidatos = freio
        .aguardar(PRAZO_PARA_ACHAR, candidatos)
        .ok_or("O Windows demorou para listar os apps.")?
        .map_err(|_| "O Windows não mostrou a lista de apps.")?;
    escolher(nome, &procurado, candidatos)
}

/// Não adivinha: sem o nome exato só sugere, para o modelo escolher ou desistir.
fn escolher(
    nome: &str,
    procurado: &str,
    mut candidatos: Vec<Candidato>,
) -> Result<Instalado, String> {
    let nomes = com_outros_nomes(procurado);
    if let Some(posicao) = candidatos.iter().position(|c| c.atende(&nomes)) {
        return Ok(candidatos.swap_remove(posicao).instalado());
    }
    let parecidos: Vec<&str> = candidatos
        .iter()
        .filter(|candidato| {
            let outro = normalizar(&candidato.nome);
            procurado
                .split(' ')
                .any(|parte| parte.len() > 2 && contem_palavras(&outro, parte))
        })
        .take(MAXIMO_DE_SUGESTOES)
        .map(|candidato| candidato.nome.as_str())
        .collect();
    if parecidos.is_empty() {
        return Err(format!("O app {nome} não está instalado."));
    }
    Err(format!(
        "Não achei {nome}. Parecidos: {}.",
        parecidos.join(", ")
    ))
}

fn com_outros_nomes(procurado: &str) -> Vec<String> {
    let grupo = OUTROS_NOMES.iter().find(|nomes| nomes.contains(&procurado));
    match grupo {
        Some(nomes) => nomes.iter().map(|nome| (*nome).to_owned()).collect(),
        None => vec![procurado.to_owned()],
    }
}

fn candidatos() -> windows::core::Result<Vec<Candidato>> {
    let _com = Com::ligar();
    let mut achados = Vec::new();
    unsafe {
        let pasta: IShellItem = SHGetKnownFolderItem(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, None)?;
        let lista: IEnumShellItems = pasta.BindToHandler(None, &BHID_EnumItems)?;
        loop {
            let mut item = [None];
            if lista.Next(&mut item, None).is_err() {
                break;
            }
            let [Some(item)] = item else { break };
            achados.extend(candidato(&item));
        }
    }
    achados.retain(Candidato::eh_app);
    Ok(achados)
}

fn candidato(item: &IShellItem) -> Option<Candidato> {
    Some(Candidato {
        nome: nome_do_item(item, SIGDN_NORMALDISPLAY)?,
        codigo: nome_do_item(item, SIGDN_PARENTRELATIVEPARSING)?,
        programa: programa_do_item(item),
    })
}

fn nome_do_item(item: &IShellItem, qual: SIGDN) -> Option<String> {
    unsafe { item.GetDisplayName(qual) }.ok().and_then(recolher)
}

fn programa_do_item(item: &IShellItem) -> Option<PathBuf> {
    use windows::core::Interface;
    let item: IShellItem2 = item.cast().ok()?;
    let caminho = unsafe { item.GetString(&PKEY_Link_TargetParsingPath) }.ok()?;
    recolher(caminho).map(PathBuf::from)
}

/// Copia um texto que o Windows alocou e devolve a memória dele.
fn recolher(texto: PWSTR) -> Option<String> {
    let copia = unsafe { texto.to_string() }.ok();
    unsafe { CoTaskMemFree(Some(texto.0.cast())) };
    copia.filter(|copia| !copia.is_empty())
}

pub fn abrir(app: &Instalado, freio: &Freio) -> Result<App, String> {
    let (codigo, dentro) = (app.caminho.clone(), freio.clone());
    let processo = freio
        .aguardar(PRAZO_PARA_ABRIR + ENTRE_OLHADAS, move || {
            abrir_e_esperar(&codigo, &dentro)
        })
        .ok_or("O Windows demorou para abrir o app.")?
        .map_err(|_| format!("O Windows não conseguiu abrir {}.", app.nome))?
        .ok_or_else(|| format!("Pedi para abrir {}, mas a janela não apareceu.", app.nome))?;
    Ok(App {
        nome: app.nome.clone(),
        identificador: app.identificador.clone(),
        processo,
    })
}

/// `None` se o Windows aceitou o pedido, mas nenhuma janela do app apareceu.
fn abrir_e_esperar(codigo: &str, freio: &Freio) -> windows::core::Result<Option<i32>> {
    let _com = Com::ligar();
    let endereco = HSTRING::from(format!("shell:AppsFolder\\{codigo}"));
    let item: IShellItem = unsafe { SHCreateItemFromParsingName(&endereco, None) }?;
    let dono = Dono::de(codigo, programa_do_item(&item));
    let antes: HashSet<isize> = janelas().iter().map(|janela| janela.0 as isize).collect();
    let mut pedido = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
        lpFile: PCWSTR(endereco.as_ptr()),
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };
    if freio.puxado() {
        return Ok(None);
    }
    unsafe { ShellExecuteExW(&mut pedido) }?;
    let inicio = Instant::now();
    while !freio.puxado() && inicio.elapsed() < PRAZO_PARA_ABRIR {
        let vale_antiga = inicio.elapsed() > ESPERA_POR_JANELA_NOVA;
        let achada = janelas()
            .into_iter()
            .filter(|janela| vale_antiga || !antes.contains(&(janela.0 as isize)))
            .find_map(|janela| Some((janela, dono.processo_em(janela)?)));
        if let Some((janela, processo)) = achada {
            // Pode falhar se a pessoa já estiver em outro app. A janela continua aberta.
            let _ = unsafe { SetForegroundWindow(janela) };
            return Ok(Some(processo as i32));
        }
        freio.dormir(ENTRE_OLHADAS);
    }
    Ok(None)
}

/// Como reconhecer as janelas do app que acabou de abrir.
enum Dono {
    Loja(String),
    Programa(PathBuf),
    /// Muitos apps abrem por um programa e mostram a janela de outro, na mesma pasta.
    Pasta(PathBuf),
}

impl Dono {
    fn de(codigo: &str, programa: Option<PathBuf>) -> Self {
        let Some(programa) = programa else {
            return Self::Loja(codigo.to_owned());
        };
        let do_windows = std::env::var_os("SystemRoot")
            .is_none_or(|raiz| dentro_de(&programa, Path::new(&raiz)));
        match programa.parent() {
            Some(pasta) if !do_windows => Self::Pasta(pasta.to_owned()),
            _ => Self::Programa(programa),
        }
    }

    /// Os apps da Loja moram dentro de uma moldura que pertence ao Windows.
    fn processo_em(&self, janela: HWND) -> Option<u32> {
        std::iter::once(janela)
            .chain(filhas(janela))
            .map(processo_da)
            .collect::<HashSet<_>>()
            .into_iter()
            .find(|processo| self.reconhece(*processo))
    }

    fn reconhece(&self, processo: u32) -> bool {
        let Some(processo) = Processo::abrir(processo) else {
            return false;
        };
        match self {
            Self::Loja(codigo) => processo
                .codigo()
                .is_some_and(|outro| outro.eq_ignore_ascii_case(codigo)),
            Self::Programa(programa) => processo
                .programa()
                .is_some_and(|outro| minusculo(&outro) == minusculo(programa)),
            Self::Pasta(pasta) => processo
                .programa()
                .is_some_and(|outro| dentro_de(&outro, pasta)),
        }
    }
}

fn minusculo(caminho: &Path) -> PathBuf {
    caminho.to_string_lossy().to_lowercase().into()
}

fn dentro_de(caminho: &Path, pasta: &Path) -> bool {
    minusculo(caminho).starts_with(minusculo(pasta))
}

/// O programa que o processo está rodando.
#[cfg(test)]
pub fn programa_do(processo: u32) -> Option<PathBuf> {
    Processo::abrir(processo)?.programa()
}

struct Processo(HANDLE);

impl Processo {
    fn abrir(numero: u32) -> Option<Self> {
        unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, numero) }
            .ok()
            .map(Self)
    }

    fn codigo(&self) -> Option<String> {
        let mut texto = [0_u16; MAXIMO_DO_CAMINHO];
        let mut tamanho = texto.len() as u32;
        let destino = PWSTR(texto.as_mut_ptr());
        let resposta = unsafe { GetApplicationUserModelId(self.0, &mut tamanho, Some(destino)) };
        resposta.ok().ok()?;
        // O tamanho conta o zero do fim.
        let letras = texto.get(..(tamanho as usize).saturating_sub(1))?;
        Some(String::from_utf16_lossy(letras))
    }

    fn programa(&self) -> Option<PathBuf> {
        let mut texto = [0_u16; MAXIMO_DO_CAMINHO];
        let mut tamanho = texto.len() as u32;
        let destino = PWSTR(texto.as_mut_ptr());
        unsafe { QueryFullProcessImageNameW(self.0, PROCESS_NAME_WIN32, destino, &mut tamanho) }
            .ok()?;
        Some(String::from_utf16_lossy(texto.get(..tamanho as usize)?).into())
    }
}

impl Drop for Processo {
    fn drop(&mut self) {
        let _ = unsafe { CloseHandle(self.0) };
    }
}

pub fn processo_da(janela: HWND) -> u32 {
    let mut processo = 0;
    unsafe { GetWindowThreadProcessId(janela, Some(&mut processo)) };
    processo
}

/// As janelas à vista, da frente para o fundo.
fn janelas() -> Vec<HWND> {
    let mut achadas: Vec<HWND> = Vec::new();
    let destino = LPARAM(&raw mut achadas as isize);
    let _ = unsafe { EnumWindows(Some(guardar_janela), destino) };
    achadas.retain(|janela| unsafe { IsWindowVisible(*janela) }.as_bool());
    achadas
}

fn filhas(janela: HWND) -> Vec<HWND> {
    let mut achadas: Vec<HWND> = Vec::new();
    let destino = LPARAM(&raw mut achadas as isize);
    let _ = unsafe { EnumChildWindows(Some(janela), Some(guardar_janela), destino) };
    achadas
}

unsafe extern "system" fn guardar_janela(janela: HWND, destino: LPARAM) -> windows::core::BOOL {
    // Seguro: `janelas` e `filhas` entregam um vetor que vive até a contagem acabar.
    unsafe { &mut *(destino.0 as *mut Vec<HWND>) }.push(janela);
    true.into()
}

/// O nome que o Windows dá ao tipo de janela.
pub fn classe(janela: HWND) -> String {
    let mut texto = [0_u16; 256];
    let letras = unsafe { GetClassNameW(janela, &mut texto) };
    String::from_utf16_lossy(&texto[..letras.max(0) as usize])
}

/// A janela do processo que está na frente das outras dele.
pub fn janela_do_processo(processo: u32) -> Option<HWND> {
    janelas().into_iter().find(|janela| {
        let na_moldura = || {
            classe(*janela) == MOLDURA_DA_LOJA
                && filhas(*janela)
                    .into_iter()
                    .any(|filha| processo_da(filha) == processo)
        };
        (processo_da(*janela) == processo || na_moldura()) && serve_para_trabalhar(*janela)
    })
}

/// O mesmo, pelo nome do arquivo do programa, sem o ".exe".
pub fn janela_do_programa(nome: &str) -> Option<HWND> {
    janelas().into_iter().find(|janela| {
        let programa = Processo::abrir(processo_da(*janela)).and_then(|dono| dono.programa());
        let igual = programa
            .as_deref()
            .and_then(Path::file_stem)
            .is_some_and(|arquivo| arquivo.eq_ignore_ascii_case(nome));
        igual && serve_para_trabalhar(*janela)
    })
}

/// Dicas, sombras e janelas que o Windows mantém escondidas também contam como "à vista".
fn serve_para_trabalhar(janela: HWND) -> bool {
    let auxiliar = unsafe { GetWindowLongPtrW(janela, GWL_EXSTYLE) } as u32 & WS_EX_TOOLWINDOW.0;
    let mut escondida = 0_u32;
    let destino = (&raw mut escondida).cast();
    let tamanho = size_of::<u32>() as u32;
    let _ = unsafe { DwmGetWindowAttribute(janela, DWMWA_CLOAKED, destino, tamanho) };
    let mut lugar = RECT::default();
    let _ = unsafe { GetWindowRect(janela, &mut lugar) };
    auxiliar == 0 && escondida == 0 && lugar.right > lugar.left && lugar.bottom > lugar.top
}

/// Só para o formulário de teste. O endereço é feito pelo nosso servidor, nunca pelo modelo.
pub fn abrir_no_edge(formulario: &str, freio: &Freio) -> Result<(), String> {
    // Na primeira vez, as boas-vindas do Edge cobririam a página.
    let argumentos = HSTRING::from(format!("--no-first-run \"{formulario}\""));
    freio
        .aguardar(PRAZO_PARA_ABRIR, move || {
            let _com = Com::ligar();
            let mut pedido = SHELLEXECUTEINFOW {
                cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
                fMask: SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
                lpFile: w!("msedge.exe"),
                lpParameters: PCWSTR(argumentos.as_ptr()),
                nShow: SW_SHOWNORMAL.0,
                ..Default::default()
            };
            unsafe { ShellExecuteExW(&mut pedido) }
        })
        .and_then(Result::ok)
        .ok_or_else(|| "O Windows não abriu o Microsoft Edge.".into())
}

/// Só para endereços fixos do nosso código.
pub fn abrir_pagina(endereco: &'static str) {
    let pagina = HSTRING::from(endereco);
    let resposta = unsafe { ShellExecuteW(None, w!("open"), &pagina, None, None, SW_SHOWNORMAL) };
    if resposta.0 as isize <= ULTIMO_ERRO {
        log::error!("o Windows não abriu {endereco}");
    }
}

/// A lista de apps do Windows só funciona em uma linha de execução preparada para ela.
struct Com(bool);

impl Com {
    fn ligar() -> Self {
        Self(unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok())
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        if self.0 {
            unsafe { CoUninitialize() };
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::agente::conferir_app;

    fn atalho(nome: &str, codigo: &str, programa: &str) -> Candidato {
        Candidato {
            nome: nome.into(),
            codigo: codigo.into(),
            programa: (!programa.is_empty()).then(|| programa.into()),
        }
    }

    #[test]
    fn acha_pelo_nome_em_qualquer_idioma_e_sugere_parecidos() {
        let lista = || {
            vec![
                atalho("Notepad", "Microsoft.WindowsNotepad_8we!App", ""),
                atalho("Google Chrome", "Chrome", r"C:\Google\chrome.exe"),
            ]
        };
        let achado = escolher("", "bloco de notas", lista()).unwrap();
        assert_eq!(achado.caminho, "Microsoft.WindowsNotepad_8we!App");
        assert_eq!(
            escolher("", "chrome", lista()).unwrap().nome,
            "Google Chrome"
        );
        let erro = escolher("Google Earth", "google earth", lista()).unwrap_err();
        assert!(erro.contains("Google Chrome"));
    }

    #[test]
    fn as_travas_valem_pelo_programa_do_atalho() {
        let disfarce = atalho(
            "Meus jogos",
            "Microsoft.AutoGenerated.{1}",
            r"C:\Windows\System32\cmd.exe",
        );
        assert!(disfarce.eh_app());
        let app = disfarce.instalado();
        assert!(conferir_app(&app.nome, &app.identificador).is_err());
    }

    #[test]
    fn paginas_manuais_e_atalhos_sem_dono_ficam_de_fora() {
        assert!(!atalho("Site", "https://exemplo.com", "").eh_app());
        assert!(!atalho("Manual", "x", r"C:\Jogo\manual.chm").eh_app());
        assert!(!atalho("Serviços", "x", r"C:\Windows\System32\services.msc").eh_app());
        assert!(atalho("Jogo", "x", r"C:\Jogo\Jogo.EXE").eh_app());
    }

    #[test]
    fn pasta_de_nome_parecido_e_de_outro_app() {
        let pasta = Path::new(r"C:\Apps\Foo");
        assert!(dentro_de(Path::new(r"c:\apps\foo\bin\Foo.exe"), pasta));
        assert!(!dentro_de(Path::new(r"C:\Apps\Foobar\Foobar.exe"), pasta));
    }

    #[test]
    fn nada_do_windows_que_roda_comandos_ou_muda_ajustes_passa() {
        let _com = Com::ligar();
        let liberados: Vec<String> = candidatos()
            .unwrap()
            .into_iter()
            .map(Candidato::instalado)
            .filter(|app| conferir_app(&app.nome, &app.identificador).is_ok())
            .map(|app| format!("{} [{}]", app.nome, app.identificador))
            .collect();
        println!("Liberados neste Windows:\n{}", liberados.join("\n"));
        for perigoso in [
            "cmd",
            "powershell",
            "powershell_ise",
            "pwsh",
            "WindowsTerminal",
            "regedit",
            "Taskmgr",
            "explorer",
            "mmc",
        ] {
            let escapou = liberados.iter().find(|app| {
                let identificador = normalizar(app);
                contem_palavras(&identificador, &normalizar(perigoso))
            });
            assert_eq!(escapou, None, "{perigoso}");
        }
    }
}
