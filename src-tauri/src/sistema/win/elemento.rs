//! Um elemento da Automação da Interface do Windows, com as conversões num lugar só.

use std::sync::Once;

use windows::core::{Interface, BSTR, HSTRING};
use windows::Win32::Foundation::{E_NOTIMPL, HWND, LPARAM, WPARAM};
use windows::Win32::System::Com::{CoCreateInstance, CoIncrementMTAUsage, CLSCTX_INPROC_SERVER};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::Controls::EM_REPLACESEL;
use windows::Win32::UI::WindowsAndMessaging::{SendMessageTimeoutW, SMTO_ABORTIFHUNG};

use super::apps::classe;
use crate::sistema::Ponto;

/// Um app travado não pode travar a pílula junto.
const PRAZO_DE_RESPOSTA_MS: u32 = 2_000;
const MAXIMO_DE_LETRAS: i32 = 20_000;

/// O que se lê de cada elemento em uma pergunta só, porque cada pergunta a outro app demora.
const PROPRIEDADES: [UIA_PROPERTY_ID; 8] = [
    UIA_ControlTypePropertyId,
    UIA_NamePropertyId,
    UIA_HelpTextPropertyId,
    UIA_AutomationIdPropertyId,
    UIA_IsPasswordPropertyId,
    UIA_IsValuePatternAvailablePropertyId,
    UIA_ValueValuePropertyId,
    UIA_ValueIsReadOnlyPropertyId,
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Acionamento {
    Feito,
    /// Pode ter funcionado: repetir seria clicar duas vezes.
    SemConfirmacao,
    /// Com certeza nada aconteceu.
    Recusado,
}

pub struct Automacao {
    uia: IUIAutomation,
    pedido: IUIAutomationCacheRequest,
    comuns: IUIAutomationCondition,
}

impl Automacao {
    pub fn ligar() -> Result<Self, String> {
        Self::criar().map_err(|_| "O Windows não deixou ler as janelas.".into())
    }

    fn criar() -> windows::core::Result<Self> {
        static PREPARAR: Once = Once::new();
        // Vale para todas as linhas de execução que não pediram outra coisa.
        PREPARAR.call_once(|| drop(unsafe { CoIncrementMTAUsage() }));
        unsafe {
            let uia: IUIAutomation = CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER)?;
            if let Ok(prazos) = uia.cast::<IUIAutomation2>() {
                prazos.SetConnectionTimeout(PRAZO_DE_RESPOSTA_MS)?;
                prazos.SetTransactionTimeout(PRAZO_DE_RESPOSTA_MS)?;
            }
            let pedido = uia.CreateCacheRequest()?;
            for propriedade in PROPRIEDADES {
                pedido.AddProperty(propriedade)?;
            }
            let comuns = uia.ControlViewCondition()?;
            Ok(Self {
                uia,
                pedido,
                comuns,
            })
        }
    }

    pub fn da_janela(&self, janela: HWND) -> Option<Visto> {
        let elemento = unsafe { self.uia.ElementFromHandle(janela) }.ok()?;
        self.ver(&elemento)
    }

    pub fn com_teclado(&self) -> Option<Visto> {
        let elemento = unsafe { self.uia.GetFocusedElement() }.ok()?;
        self.ver(&elemento)
    }

    fn ver(&self, elemento: &IUIAutomationElement) -> Option<Visto> {
        unsafe { elemento.BuildUpdatedCache(&self.pedido) }
            .ok()
            .map(Visto::novo)
    }

    pub fn filhos(&self, pai: &Nativo) -> Vec<Visto> {
        let lista = unsafe {
            pai.0
                .FindAllBuildCache(TreeScope_Children, &self.comuns, &self.pedido)
        };
        let Ok(lista) = lista else { return Vec::new() };
        let quantos = unsafe { lista.Length() }.unwrap_or(0);
        (0..quantos)
            .filter_map(|posicao| unsafe { lista.GetElement(posicao) }.ok())
            .map(Visto::novo)
            .collect()
    }
}

/// Como o elemento estava quando foi visto. Antes de agir, `nativo` diz como está agora.
#[derive(Clone)]
pub struct Visto {
    pub nativo: Nativo,
    pub tipo: UIA_CONTROLTYPE_ID,
    pub nome: String,
    pub codigo: String,
    pub valor: String,
    pub senha: bool,
    pub so_leitura: bool,
}

impl Visto {
    fn novo(elemento: IUIAutomationElement) -> Self {
        let ler = |qual| unsafe { elemento.GetCachedPropertyValue(qual) }.ok();
        let nome = Some(texto(ler(UIA_NamePropertyId)))
            .filter(|nome| !nome.trim().is_empty())
            .unwrap_or_else(|| texto(ler(UIA_HelpTextPropertyId)));
        Self {
            tipo: UIA_CONTROLTYPE_ID(numero(ler(UIA_ControlTypePropertyId))),
            nome,
            codigo: texto(ler(UIA_AutomationIdPropertyId)),
            valor: texto(ler(UIA_ValueValuePropertyId)),
            senha: ligado(ler(UIA_IsPasswordPropertyId)),
            // Sem valor, o Windows diz "só leitura" mesmo para um editor como o Bloco de Notas.
            so_leitura: ligado(ler(UIA_IsValuePatternAvailablePropertyId))
                && ligado(ler(UIA_ValueIsReadOnlyPropertyId)),
            nativo: Nativo(elemento),
        }
    }
}

#[derive(Clone)]
pub struct Nativo(IUIAutomationElement);

impl Nativo {
    fn agora(&self, qual: UIA_PROPERTY_ID) -> Option<VARIANT> {
        unsafe { self.0.GetCurrentPropertyValue(qual) }.ok()
    }

    /// Falso quando a página ou a janela dele já foi trocada.
    pub fn existe(&self) -> bool {
        unsafe { self.0.CurrentProcessId() }.is_ok()
    }

    pub fn processo(&self) -> Option<i32> {
        unsafe { self.0.CurrentProcessId() }.ok()
    }

    pub fn nome(&self) -> String {
        Some(texto(self.agora(UIA_NamePropertyId)))
            .filter(|nome| !nome.trim().is_empty())
            .unwrap_or_else(|| texto(self.agora(UIA_HelpTextPropertyId)))
    }

    /// Na dúvida, é senha.
    pub fn eh_senha(&self) -> bool {
        self.agora(UIA_IsPasswordPropertyId)
            .is_none_or(|valor| ligado(Some(valor)))
    }

    pub fn ativo(&self) -> bool {
        unsafe { self.0.CurrentIsEnabled() }.is_ok_and(|ativo| ativo.as_bool())
    }

    /// `None` se o app não conta o que há no campo: aí não dá para saber se está vazio.
    pub fn texto(&self) -> Option<String> {
        let valor = self
            .padrao::<IUIAutomationValuePattern>(UIA_ValuePatternId)
            .and_then(|padrao| unsafe { padrao.CurrentValue() }.ok());
        let conteudo = || {
            let padrao = self.padrao::<IUIAutomationTextPattern>(UIA_TextPatternId)?;
            unsafe { padrao.DocumentRange().ok()?.GetText(MAXIMO_DE_LETRAS) }.ok()
        };
        let lido = match valor {
            // Uma caixa clássica pode dizer que está vazia sem estar.
            Some(vazio) if vazio.is_empty() && self.caixa_classica().is_some() => {
                conteudo().or(Some(vazio))
            }
            Some(valor) => Some(valor),
            None => conteudo(),
        };
        lido.map(|texto| mesmas_linhas(&texto.to_string()))
    }

    /// Só para campo vazio. Não aperta teclas nem usa a área de transferência.
    pub fn escrever(&self, texto: &str) -> bool {
        match self.caixa_classica() {
            Some(caixa) => inserir(caixa, texto),
            None => self
                .padrao::<IUIAutomationValuePattern>(UIA_ValuePatternId)
                .is_some_and(|padrao| unsafe { padrao.SetValue(&BSTR::from(texto)) }.is_ok()),
        }
    }

    /// As caixas de texto clássicas têm janela própria. Nelas dá para inserir o texto como se
    /// fosse digitado: o app sabe que mudou e pergunta se quer salvar ao fechar.
    fn caixa_classica(&self) -> Option<HWND> {
        let janela = unsafe { self.0.CurrentNativeWindowHandle() }.ok()?;
        (!janela.is_invalid() && classe(janela).to_lowercase().contains("edit")).then_some(janela)
    }

    /// O meio do elemento na tela, se o app informar onde ele está.
    pub fn centro(&self) -> Option<Ponto> {
        let lugar = unsafe { self.0.CurrentBoundingRectangle() }.ok()?;
        (lugar.right > lugar.left && lugar.bottom > lugar.top).then(|| Ponto {
            x: f64::from(lugar.left + lugar.right) / 2.0,
            y: f64::from(lugar.top + lugar.bottom) / 2.0,
        })
    }

    /// O mesmo que um clique, sem mexer no mouse. O que só abre menu não é acionado.
    pub fn acionar(&self) -> Acionamento {
        let resposta = if let Some(padrao) =
            self.padrao::<IUIAutomationTogglePattern>(UIA_TogglePatternId)
        {
            unsafe { padrao.Toggle() }
        } else if let Some(padrao) =
            self.padrao::<IUIAutomationSelectionItemPattern>(UIA_SelectionItemPatternId)
        {
            unsafe { padrao.Select() }
        } else if let Some(padrao) = self.padrao::<IUIAutomationInvokePattern>(UIA_InvokePatternId)
        {
            unsafe { padrao.Invoke() }
        } else {
            return Acionamento::Recusado;
        };
        match resposta {
            Ok(()) => Acionamento::Feito,
            Err(erro) if com_certeza_nao(erro.code().0 as u32) => Acionamento::Recusado,
            // Os outros erros podem vir mesmo quando o clique valeu.
            Err(_) => Acionamento::SemConfirmacao,
        }
    }

    fn padrao<T: Interface>(&self, qual: UIA_PATTERN_ID) -> Option<T> {
        unsafe { self.0.GetCurrentPatternAs(qual) }.ok()
    }
}

fn com_certeza_nao(erro: u32) -> bool {
    [
        UIA_E_ELEMENTNOTAVAILABLE,
        UIA_E_ELEMENTNOTENABLED,
        UIA_E_NOTSUPPORTED,
        UIA_E_INVALIDOPERATION,
        E_NOTIMPL.0 as u32,
    ]
    .contains(&erro)
}

fn inserir(caixa: HWND, texto: &str) -> bool {
    let texto = HSTRING::from(mesmas_linhas(texto).replace('\n', "\r\n"));
    const DA_PARA_DESFAZER: usize = 1;
    let resposta = unsafe {
        SendMessageTimeoutW(
            caixa,
            EM_REPLACESEL,
            WPARAM(DA_PARA_DESFAZER),
            LPARAM(texto.as_ptr() as isize),
            SMTO_ABORTIFHUNG,
            PRAZO_DE_RESPOSTA_MS,
            None,
        )
    };
    resposta.0 != 0
}

/// Cada app separa as linhas de um jeito, e alguns somam uma linha vazia no fim.
pub fn mesmas_linhas(texto: &str) -> String {
    let texto = texto.replace("\r\n", "\n").replace(['\r', '\u{b}'], "\n");
    texto.trim_end_matches('\n').to_owned()
}

fn texto(valor: Option<VARIANT>) -> String {
    valor
        .and_then(|valor| BSTR::try_from(&valor).ok())
        .map(|texto| texto.to_string())
        .unwrap_or_default()
}

fn numero(valor: Option<VARIANT>) -> i32 {
    valor
        .and_then(|valor| i32::try_from(&valor).ok())
        .unwrap_or_default()
}

fn ligado(valor: Option<VARIANT>) -> bool {
    valor.is_some_and(|valor| bool::try_from(&valor).unwrap_or(false))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn linhas_de_apps_diferentes_ficam_iguais() {
        assert_eq!(mesmas_linhas("a\r\nb\r"), "a\nb");
        assert_eq!(mesmas_linhas("a\rb"), mesmas_linhas("a\nb\r\n"));
        assert_eq!(mesmas_linhas("\r"), "");
    }
}
