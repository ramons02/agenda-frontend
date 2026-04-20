use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct Props {
    pub titulo: String,
    pub mensagem: String,
    pub on_confirmar: Callback<()>,
    pub on_cancelar: Callback<()>,
}

#[function_component(ModalConfirm)]
pub fn modal_confirm(props: &Props) -> Html {
    let on_confirmar = {
        let cb = props.on_confirmar.clone();
        Callback::from(move |_| cb.emit(()))
    };
    let on_cancelar = {
        let cb = props.on_cancelar.clone();
        Callback::from(move |_| cb.emit(()))
    };

    html! {
        <div class="modal-overlay">
            <div class="modal" style="max-width: 420px;">
                <div class="modal-header">
                    <div>
                        <h3>{ &props.titulo }</h3>
                    </div>
                    <button class="modal-close" onclick={on_cancelar.clone()}>{ "×" }</button>
                </div>
                <div class="modal-body">
                    <p style="color: var(--ink-muted); font-size: 14px; line-height: 1.6;">
                        { &props.mensagem }
                    </p>
                </div>
                <div class="modal-footer">
                    <button class="btn btn-secondary" onclick={on_cancelar}>
                        { "Cancelar" }
                    </button>
                    <button class="btn btn-danger" onclick={on_confirmar}>
                        { "Confirmar Exclusão" }
                    </button>
                </div>
            </div>
        </div>
    }
}
