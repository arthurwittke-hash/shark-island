//! Um elemento da API de Acessibilidade, com as conversões num lugar só.

use std::ffi::c_void;
use std::ptr::{null, NonNull};

use crate::sistema::Ponto;
use objc2_application_services::{AXError, AXUIElement, AXValue, AXValueType};
use objc2_core_foundation::{
    CFArray, CFBoolean, CFNumber, CFRange, CFRetained, CFString, CFType, CGPoint, CGSize, CFURL,
};

/// Um app travado não pode travar a pílula junto.
const PRAZO_DE_RESPOSTA_S: f32 = 2.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Acionamento {
    Feito,
    /// Pode ter funcionado: repetir seria clicar duas vezes.
    SemConfirmacao,
    /// Com certeza nada aconteceu.
    Recusado,
}

#[derive(Clone)]
pub struct Nativo(CFRetained<AXUIElement>);

impl Nativo {
    pub fn do_app(processo: i32) -> Self {
        // No elemento "do sistema inteiro", o prazo vale para todos os outros.
        unsafe { AXUIElement::new_system_wide().set_messaging_timeout(PRAZO_DE_RESPOSTA_S) };
        Self(unsafe { AXUIElement::new_application(processo) })
    }

    fn atributo(&self, nome: &'static str) -> Option<CFRetained<CFType>> {
        let mut valor: *const CFType = null();
        let destino = NonNull::from(&mut valor);
        let erro = unsafe {
            self.0
                .copy_attribute_value(&CFString::from_static_str(nome), destino)
        };
        if erro != AXError::Success {
            return None;
        }
        // Seguro: "copy" entrega a posse do valor a quem chamou.
        NonNull::new(valor.cast_mut()).map(|valor| unsafe { CFRetained::from_raw(valor) })
    }

    pub fn texto(&self, nome: &'static str) -> Option<String> {
        let valor = self.atributo(nome)?;
        valor.downcast_ref::<CFString>().map(ToString::to_string)
    }

    pub fn endereco(&self, nome: &'static str) -> Option<String> {
        let valor = self.atributo(nome)?;
        valor
            .downcast_ref::<CFURL>()
            .map(|url| url.string().to_string())
    }

    pub fn numero(&self, nome: &'static str) -> Option<i64> {
        self.atributo(nome)?.downcast_ref::<CFNumber>()?.as_i64()
    }

    pub fn ligado(&self, nome: &'static str) -> Option<bool> {
        Some(self.atributo(nome)?.downcast_ref::<CFBoolean>()?.as_bool())
    }

    pub fn elemento(&self, nome: &'static str) -> Option<Self> {
        self.atributo(nome)?
            .downcast::<AXUIElement>()
            .ok()
            .map(Self)
    }

    pub fn filhos(&self) -> Vec<Self> {
        let Some(valor) = self.atributo("AXChildren") else {
            return Vec::new();
        };
        let Some(lista) = valor.downcast_ref::<CFArray>() else {
            return Vec::new();
        };
        // Seguro: todo item de um CFArray de atributos é um objeto do CoreFoundation.
        let lista = unsafe { lista.cast_unchecked::<CFType>() };
        lista
            .iter()
            .filter_map(|filho| filho.downcast::<AXUIElement>().ok().map(Self))
            .collect()
    }

    /// Onde está o cursor e quanto texto está selecionado.
    pub fn selecao(&self) -> Option<CFRange> {
        let valor = self.atributo("AXSelectedTextRange")?;
        let mut trecho = CFRange {
            location: 0,
            length: 0,
        };
        let destino = NonNull::from(&mut trecho).cast::<c_void>();
        let lido = unsafe {
            valor
                .downcast_ref::<AXValue>()?
                .value(AXValueType::CFRange, destino)
        };
        lido.then_some(trecho)
    }

    /// O meio do elemento na tela, se o app informar onde ele está.
    pub fn centro(&self) -> Option<Ponto> {
        let canto: CGPoint = self.medida("AXPosition", AXValueType::CGPoint)?;
        let tamanho: CGSize = self.medida("AXSize", AXValueType::CGSize)?;
        (tamanho.width > 0.0 && tamanho.height > 0.0).then_some(Ponto {
            x: canto.x + tamanho.width / 2.0,
            y: canto.y + tamanho.height / 2.0,
        })
    }

    /// `T` precisa ser a estrutura que `tipo` descreve.
    fn medida<T: Default>(&self, nome: &'static str, tipo: AXValueType) -> Option<T> {
        let valor = self.atributo(nome)?;
        let mut medida = T::default();
        let destino = NonNull::from(&mut medida).cast::<c_void>();
        let lido = unsafe { valor.downcast_ref::<AXValue>()?.value(tipo, destino) };
        lido.then_some(medida)
    }

    pub fn selecionar(&self, mut trecho: CFRange) -> bool {
        let origem = NonNull::from(&mut trecho).cast::<c_void>();
        unsafe { AXValue::new(AXValueType::CFRange, origem) }.is_some_and(|valor| {
            self.mudar("AXSelectedTextRange", valor.as_ref()) == AXError::Success
        })
    }

    pub fn mudar_texto(&self, nome: &'static str, texto: &str) -> bool {
        self.escrever_em(nome, texto) == AXError::Success.0
    }

    /// Devolve o código do macOS (0 é sucesso). Há apps que recusam e mesmo assim mudam.
    pub fn escrever_em(&self, nome: &'static str, texto: &str) -> i32 {
        self.mudar(nome, CFString::from_str(texto).as_ref()).0
    }

    /// Põe o cursor no elemento. Devolve o código do macOS.
    pub fn focar(&self) -> i32 {
        self.mudar("AXFocused", CFBoolean::new(true).as_ref()).0
    }

    fn mudar(&self, nome: &'static str, valor: &CFType) -> AXError {
        unsafe {
            self.0
                .set_attribute_value(&CFString::from_static_str(nome), valor)
        }
    }

    /// O mesmo que um clique, sem mexer no mouse.
    pub fn acionar(&self) -> Acionamento {
        match unsafe { self.0.perform_action(&CFString::from_static_str("AXPress")) } {
            AXError::Success => Acionamento::Feito,
            AXError::ActionUnsupported
            | AXError::NotImplemented
            | AXError::InvalidUIElement
            | AXError::IllegalArgument
            | AXError::APIDisabled => Acionamento::Recusado,
            // Os outros erros podem vir mesmo quando o clique valeu.
            _ => Acionamento::SemConfirmacao,
        }
    }

    pub fn eh_senha(&self) -> bool {
        self.texto("AXSubrole").as_deref() == Some("AXSecureTextField")
    }
}
