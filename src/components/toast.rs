use yew::prelude::*;

#[derive(Debug, Clone, PartialEq)]
pub enum ToastTipo {
    Sucesso,
    Erro,
    Info,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ToastMsg {
    pub texto: String,
    pub tipo: ToastTipo,
}

impl ToastMsg {
    pub fn sucesso(texto: impl Into<String>) -> Self {
        Self { texto: texto.into(), tipo: ToastTipo::Sucesso }
    }
    pub fn erro(texto: impl Into<String>) -> Self {
        Self { texto: texto.into(), tipo: ToastTipo::Erro }
    }
}

#[derive(Properties, PartialEq)]
pub struct Props {
    pub toasts: Vec<ToastMsg>,
}

#[function_component(ToastContainer)]
pub fn toast_container(props: &Props) -> Html {
    html! {
        <div class="toast-container">
            { for props.toasts.iter().map(|t| {
                let classe = match t.tipo {
                    ToastTipo::Sucesso => "toast success",
                    ToastTipo::Erro    => "toast error",
                    ToastTipo::Info    => "toast",
                };
                let icon = match t.tipo {
                    ToastTipo::Sucesso => "✓",
                    ToastTipo::Erro    => "✕",
                    ToastTipo::Info    => "i",
                };
                html! {
                    <div class={classe}>
                        <span>{ icon }</span>
                        { &t.texto }
                    </div>
                }
            })}
        </div>
    }
}
