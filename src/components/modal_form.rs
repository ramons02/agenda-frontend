use yew::prelude::*;
use crate::models::{Categoria, ContatoForm};

// ============================================================
// Props do ModalForm
// ============================================================
#[derive(Properties, PartialEq)]
pub struct Props {
    pub titulo: String,
    pub subtitulo: String,
    pub form: ContatoForm,
    pub on_change: Callback<ContatoForm>,
    pub on_submit: Callback<()>,
    pub on_cancel: Callback<()>,
    pub salvando: bool,
}

// ============================================================
// Modal com formulário completo de contato
// ============================================================
#[function_component(ModalForm)]
pub fn modal_form(props: &Props) -> Html {
    let form = props.form.clone();

    // Helper para atualizar campo
    macro_rules! on_input {
        ($field:ident) => {{
            let on_change = props.on_change.clone();
            let form = form.clone();
            Callback::from(move |e: InputEvent| {
                let input = e.target_unchecked_into::<web_sys::HtmlInputElement>();
                let mut f = form.clone();
                f.$field = input.value();
                on_change.emit(f);
            })
        }};
    }

    let on_categoria = {
        let on_change = props.on_change.clone();
        let form = form.clone();
        Callback::from(move |e: Event| {
            let select = e.target_unchecked_into::<web_sys::HtmlSelectElement>();
            let mut f = form.clone();
            f.categoria = match select.value().as_str() {
                "TRABALHO" => Categoria::Trabalho,
                "FAMILIA"  => Categoria::Familia,
                "AMIGO"    => Categoria::Amigo,
                "OUTRO"    => Categoria::Outro,
                _          => Categoria::Pessoal,
            };
            on_change.emit(f);
        })
    };

    let on_obs = {
        let on_change = props.on_change.clone();
        let form = form.clone();
        Callback::from(move |e: InputEvent| {
            let ta = e.target_unchecked_into::<web_sys::HtmlTextAreaElement>();
            let mut f = form.clone();
            f.observacoes = ta.value();
            on_change.emit(f);
        })
    };

    let on_submit = {
        let cb = props.on_submit.clone();
        Callback::from(move |_| cb.emit(()))
    };

    let on_cancel = {
        let cb = props.on_cancel.clone();
        Callback::from(move |_| cb.emit(()))
    };

    let cat_val = match &props.form.categoria {
        Categoria::Trabalho => "TRABALHO",
        Categoria::Familia  => "FAMILIA",
        Categoria::Amigo    => "AMIGO",
        Categoria::Outro    => "OUTRO",
        _                   => "PESSOAL",
    };

    html! {
        <div class="modal-overlay">
            <div class="modal">

                // ── Header ──
                <div class="modal-header">
                    <div>
                        <h3>{ &props.titulo }</h3>
                        <p>{ &props.subtitulo }</p>
                    </div>
                    <button class="modal-close" onclick={on_cancel.clone()}>{ "×" }</button>
                </div>

                // ── Body ──
                <div class="modal-body">
                    <div class="form-grid">

                        // Nome
                        <div class="form-group">
                            <label class="form-label">{ "Nome *" }</label>
                            <input
                                class="form-input"
                                type="text"
                                placeholder="Ex: João"
                                value={props.form.nome.clone()}
                                oninput={on_input!(nome)}
                            />
                        </div>

                        // Sobrenome
                        <div class="form-group">
                            <label class="form-label">{ "Sobrenome" }</label>
                            <input
                                class="form-input"
                                type="text"
                                placeholder="Ex: Silva"
                                value={props.form.sobrenome.clone()}
                                oninput={on_input!(sobrenome)}
                            />
                        </div>

                        // E-mail
                        <div class="form-group">
                            <label class="form-label">{ "E-mail" }</label>
                            <input
                                class="form-input"
                                type="email"
                                placeholder="email@exemplo.com"
                                value={props.form.email.clone()}
                                oninput={on_input!(email)}
                            />
                        </div>

                        // Categoria
                        <div class="form-group">
                            <label class="form-label">{ "Categoria" }</label>
                            <select
                                class="form-select"
                                value={cat_val}
                                onchange={on_categoria}
                            >
                                <option value="PESSOAL">{ "Pessoal" }</option>
                                <option value="TRABALHO">{ "Trabalho" }</option>
                                <option value="FAMILIA">{ "Família" }</option>
                                <option value="AMIGO">{ "Amigo" }</option>
                                <option value="OUTRO">{ "Outro" }</option>
                            </select>
                        </div>

                        // Seção: Contato
                        <div class="form-section full">{ "Telefones" }</div>

                        // Telefone
                        <div class="form-group">
                            <label class="form-label">{ "Telefone" }</label>
                            <input
                                class="form-input"
                                type="tel"
                                placeholder="(11) 1234-5678"
                                value={props.form.telefone.clone()}
                                oninput={on_input!(telefone)}
                            />
                        </div>

                        // Celular
                        <div class="form-group">
                            <label class="form-label">{ "Celular" }</label>
                            <input
                                class="form-input"
                                type="tel"
                                placeholder="(11) 9 9999-9999"
                                value={props.form.celular.clone()}
                                oninput={on_input!(celular)}
                            />
                        </div>

                        // Seção: Endereço
                        <div class="form-section full">{ "Endereço" }</div>

                        // Endereço
                        <div class="form-group full">
                            <label class="form-label">{ "Endereço" }</label>
                            <input
                                class="form-input"
                                type="text"
                                placeholder="Rua, número, complemento"
                                value={props.form.endereco.clone()}
                                oninput={on_input!(endereco)}
                            />
                        </div>

                        // Cidade
                        <div class="form-group">
                            <label class="form-label">{ "Cidade" }</label>
                            <input
                                class="form-input"
                                type="text"
                                placeholder="São Paulo"
                                value={props.form.cidade.clone()}
                                oninput={on_input!(cidade)}
                            />
                        </div>

                        // Estado
                        <div class="form-group">
                            <label class="form-label">{ "Estado (UF)" }</label>
                            <input
                                class="form-input"
                                type="text"
                                placeholder="SP"
                                maxlength="2"
                                value={props.form.estado.clone()}
                                oninput={on_input!(estado)}
                            />
                        </div>

                        // Seção: Outros
                        <div class="form-section full">{ "Informações Adicionais" }</div>

                        // Data nascimento
                        <div class="form-group">
                            <label class="form-label">{ "Data de Nascimento" }</label>
                            <input
                                class="form-input"
                                type="date"
                                value={props.form.data_nascimento.clone()}
                                oninput={on_input!(data_nascimento)}
                            />
                        </div>

                        // CEP
                        <div class="form-group">
                            <label class="form-label">{ "CEP" }</label>
                            <input
                                class="form-input"
                                type="text"
                                placeholder="00000-000"
                                value={props.form.cep.clone()}
                                oninput={on_input!(cep)}
                            />
                        </div>

                        // Observações
                        <div class="form-group full">
                            <label class="form-label">{ "Observações" }</label>
                            <textarea
                                class="form-textarea"
                                placeholder="Anotações sobre o contato..."
                                value={props.form.observacoes.clone()}
                                oninput={on_obs}
                            />
                        </div>

                    </div>
                </div>

                // ── Footer ──
                <div class="modal-footer">
                    <button class="btn btn-secondary" onclick={on_cancel}>
                        { "Cancelar" }
                    </button>
                    <button
                        class="btn btn-primary"
                        onclick={on_submit}
                        disabled={props.salvando || props.form.nome.is_empty()}
                    >
                        if props.salvando {
                            { "Salvando..." }
                        } else {
                            { "Salvar Contato" }
                        }
                    </button>
                </div>

            </div>
        </div>
    }
}
