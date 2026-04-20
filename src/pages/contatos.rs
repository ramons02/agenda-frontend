use yew::prelude::*;
use wasm_bindgen_futures::spawn_local;
use gloo_console::log;


use crate::api;
use crate::models::{Contato, ContatoForm, PaginaContatos};
use crate::components::modal_form::ModalForm;
use crate::components::modal_confirm::ModalConfirm;
use crate::components::toast::{ToastContainer, ToastMsg};

// ============================================================
// Estado da modal
// ============================================================
#[derive(Clone, PartialEq)]
enum ModalState {
    Fechado,
    Criar,
    Editar(Contato),
    Confirmar(u64, String), // id, nome
}

// ============================================================
// Página de Contatos — CRUD completo
// ============================================================
#[function_component(ContatosPage)]
pub fn contatos_page() -> Html {
    // Estado da lista
    let pagina_data = use_state(|| None::<PaginaContatos>);
    let carregando  = use_state(|| false);
    let busca       = use_state(String::new);
    let pagina_num  = use_state(|| 0u32);

    // Estado da modal e formulário
    let modal       = use_state(|| ModalState::Fechado);
    let form        = use_state(ContatoForm::default);
    let salvando    = use_state(|| false);

    // Toast notifications
    let toasts      = use_state(Vec::<ToastMsg>::new);

    // ── Função para adicionar toast ──
    let _add_toast = {
        let toasts = toasts.clone();
        move |msg: ToastMsg| {
            let mut lista = (*toasts).clone();
            lista.push(msg);
            toasts.set(lista);
            // Auto-remover após 3s usando um timeout simples
        }
    };

    // ── Função para carregar contatos ──
    let carregar = {
        let pagina_data = pagina_data.clone();
        let carregando  = carregando.clone();
        let busca       = busca.clone();
        let pagina_num  = pagina_num.clone();

        Callback::from(move |_: MouseEvent| {
            let pd  = pagina_data.clone();
            let car = carregando.clone();
            let b   = (*busca).clone();
            let p   = *pagina_num;

            car.set(true);
            spawn_local(async move {
                let busca_opt = if b.is_empty() { None } else { Some(b.as_str()) };
                match api::listar_contatos(p, 10, busca_opt).await {
                    Ok(data) => { pd.set(Some(data)); }
                    Err(e)   => { log!(format!("Erro ao carregar: {}", e)); }
                }
                car.set(false);
            });
        })
    };

    // Carregar ao montar e quando busca/página mudar
    {
        let carregar  = carregar.clone();
        let busca_dep = (*busca).clone();
        let pag_dep   = *pagina_num;
        use_effect_with((busca_dep, pag_dep), move |_| {
            carregar.emit(MouseEvent::new("click").unwrap());
            || ()
        });
    }

    // ── Handler busca ──
    let on_busca = {
        let busca      = busca.clone();
        let pagina_num = pagina_num.clone();
        Callback::from(move |e: InputEvent| {
            let input = e.target_unchecked_into::<web_sys::HtmlInputElement>();
            busca.set(input.value());
            pagina_num.set(0);
        })
    };

    // ── Abrir modal criar ──
    let abrir_criar = {
        let modal = modal.clone();
        let form  = form.clone();
        Callback::from(move |_: MouseEvent| {
            form.set(ContatoForm::default());
            modal.set(ModalState::Criar);
        })
    };

    // ── Abrir modal editar ──
    let abrir_editar = {
        let modal = modal.clone();
        let form  = form.clone();
        Callback::from(move |contato: Contato| {
            form.set(ContatoForm::from_contato(&contato));
            modal.set(ModalState::Editar(contato));
        })
    };

    // ── Abrir modal confirmar exclusão ──
    let abrir_deletar = {
        let modal = modal.clone();
        Callback::from(move |(id, nome): (u64, String)| {
            modal.set(ModalState::Confirmar(id, nome));
        })
    };

    // ── Fechar modal ──
    let fechar_modal = {
        let modal = modal.clone();
        Callback::from(move |_: MouseEvent| modal.set(ModalState::Fechado))
    };

    // ── Atualizar form ──
    let on_form_change = {
        let form = form.clone();
        Callback::from(move |novo: ContatoForm| form.set(novo))
    };

    // ── Submeter formulário (criar ou editar) ──
    let on_submit = {
        let modal    = modal.clone();
        let form     = form.clone();
        let salvando = salvando.clone();
        let carregar = carregar.clone();
        let toasts   = toasts.clone();

        Callback::from(move |_: MouseEvent| {
            let m  = (*modal).clone();
            let f  = (*form).clone();
            let s  = salvando.clone();
            let c  = carregar.clone();
            let md = modal.clone();
            let ts = toasts.clone();

            s.set(true);
            spawn_local(async move {
                let resultado = match &m {
                    ModalState::Criar => {
                        api::criar_contato(&f).await.map(|_| "Contato criado com sucesso!")
                    }
                    ModalState::Editar(contato) => {
                        api::atualizar_contato(contato.id, &f).await.map(|_| "Contato atualizado!")
                    }
                    _ => Ok(""),
                };

                match resultado {
                    Ok(msg) => {
                        md.set(ModalState::Fechado);
                        c.emit(MouseEvent::new("click").unwrap());
                        let mut lista = (*ts).clone();
                        lista.push(ToastMsg::sucesso(msg));
                        ts.set(lista);
                    }
                    Err(e) => {
                        let mut lista = (*ts).clone();
                        lista.push(ToastMsg::erro(format!("Erro: {}", e)));
                        ts.set(lista);
                    }
                }
                s.set(false);
            });
        })
    };

    // ── Confirmar exclusão ──
    let on_confirmar_delete = {
        let modal    = modal.clone();
        let carregar = carregar.clone();
        let toasts   = toasts.clone();

        Callback::from(move |_: MouseEvent| {
            let m  = (*modal).clone();
            let md = modal.clone();
            let c  = carregar.clone();
            let ts = toasts.clone();

            if let ModalState::Confirmar(id, _) = m {
                spawn_local(async move {
                    match api::deletar_contato(id).await {
                        Ok(_) => {
                            md.set(ModalState::Fechado);
                            c.emit(MouseEvent::new("click").unwrap());
                            let mut lista = (*ts).clone();
                            lista.push(ToastMsg::sucesso("Contato removido!"));
                            ts.set(lista);
                        }
                        Err(e) => {
                            let mut lista = (*ts).clone();
                            lista.push(ToastMsg::erro(format!("Erro ao deletar: {}", e)));
                            ts.set(lista);
                            md.set(ModalState::Fechado);
                        }
                    }
                });
            }
        })
    };

    // ── Paginação ──
    let pagina_anterior = {
        let pagina_num = pagina_num.clone();
        Callback::from(move |_: MouseEvent| {
            if *pagina_num > 0 {
                pagina_num.set(*pagina_num - 1);
            }
        })
    };

    let proxima_pagina = {
        let pagina_num  = pagina_num.clone();
        let pagina_data = pagina_data.clone();
        Callback::from(move |_: MouseEvent| {
            if let Some(pd) = (*pagina_data).clone() {
                if *pagina_num + 1 < pd.total_pages as u32 {
                    pagina_num.set(*pagina_num + 1);
                }
            }
        })
    };

    // ============================================================
    // RENDER
    // ============================================================
    let modal_state  = (*modal).clone();
    let form_state   = (*form).clone();
    let salvando_val = *salvando;

    html! {
        <>
            // ── Header ──
            <div class="page-header">
                <div class="page-header-left">
                    <h2>{ "Contatos" }</h2>
                    <p>
                        if let Some(pd) = (*pagina_data).clone() {
                            { format!("{} contato(s) encontrado(s)", pd.total_elements) }
                        } else {
                            { "Carregando..." }
                        }
                    </p>
                </div>
                <button class="btn btn-primary" onclick={abrir_criar.clone()}>
                    { "+ Novo Contato" }
                </button>
            </div>

            // ── Body ──
            <div class="page-body">

                // Barra de busca
                <div class="search-bar">
                    <div class="search-input-wrap">
                        <input
                            class="search-input"
                            type="search"
                            placeholder="Buscar por nome, email, telefone..."
                            value={(*busca).clone()}
                            oninput={on_busca}
                        />
                    </div>
                    <button class="btn btn-secondary" onclick={carregar.clone()}>
                        { "↺ Atualizar" }
                    </button>
                </div>

                // Loading
                if *carregando {
                    <div class="loading">
                        <div class="spinner"></div>
                        { "Carregando contatos..." }
                    </div>
                }

                // Tabela
                if let Some(pd) = (*pagina_data).clone() {
                    if pd.content.is_empty() {
                        <div class="empty-state">
                            <span class="empty-icon">{ "◎" }</span>
                            <h3>{ "Nenhum contato encontrado" }</h3>
                            <p>{ "Adicione seu primeiro contato clicando em \"+ Novo Contato\"" }</p>
                            <button class="btn btn-primary" onclick={abrir_criar.clone()}>
                                { "+ Novo Contato" }
                            </button>
                        </div>
                    } else {
                        <div class="table-wrap">
                            <table class="table">
                                <thead>
                                    <tr>
                                        <th>{ "Contato" }</th>
                                        <th>{ "Telefone" }</th>
                                        <th>{ "Cidade" }</th>
                                        <th>{ "Categoria" }</th>
                                        <th></th>
                                    </tr>
                                </thead>
                                // Procure a parte do { for pd.content.into_iter().map(|c| { ...
                                <tbody>
                                    { for pd.content.into_iter().map(|c| {
                                        let contato = c.clone();
                                        let contato_edit = c.clone();
                                        let contato_view = c.clone(); // Para o guia rápido
                                        let nome_del = c.nome_completo();
                                        let id_del   = c.id;
                                        let cor      = c.categoria.avatar_color().to_string();
                                        let iniciais = c.iniciais();
                                        let cat_cls  = c.categoria.css_class().to_string();
                                        let cat_lbl  = c.categoria.label().to_string();
                                        let email    = c.email.clone().unwrap_or_default();
                                        let cidade   = c.cidade.clone().unwrap_or_else(|| "—".to_string());

                                        // Lógica de telefone melhorada
                                        let tel = match (c.celular.as_ref(), c.telefone.as_ref()) {
                                            (Some(cel), _) if !cel.is_empty() => cel.clone(),
                                            (_, Some(fixo)) if !fixo.is_empty() => fixo.clone(),
                                            _ => "—".to_string(),
                                        };

                                        // Callback para o Guia Rápido (você pode usar o mesmo sistema de modal que já tem)
                                        let on_view = {
                                            let cb = abrir_editar.clone(); // Por enquanto abre a edição, ou crie um ModalState::Visualizar
                                            let ct = contato_view.clone();
                                            Callback::from(move |_: MouseEvent| cb.emit(ct.clone()))
                                        };

                                        let on_edit = {
                                            let cb = abrir_editar.clone();
                                            let ct = contato_edit.clone();
                                            Callback::from(move |_: MouseEvent| cb.emit(ct.clone()))
                                        };

                                        let on_del = {
                                            let cb = abrir_deletar.clone();
                                            Callback::from(move |_: MouseEvent| cb.emit((id_del, nome_del.clone())))
                                        };

                                        html! {
                                            <tr key={contato.id}>
                                                <td>
                                                    <div class="contact-cell" onclick={on_view} style="cursor: pointer;">
                                                        <div class="avatar" style={format!("background: {};", cor)}>
                                                            { iniciais }
                                                        </div>
                                                        <div>
                                                            <strong class="contact-name">{ contato.nome_completo() }</strong>
                                                            <small>{ email }</small>
                                                        </div>
                                                    </div>
                                                </td>
                                                <td class="muted">{ tel }</td>
                                                <td class="muted">{ cidade }</td>
                                                <td>
                                                    <span class={cat_cls}>{ cat_lbl }</span>
                                                </td>
                                                <td>
                                                    <div class="actions">
                                                        <button class="btn-icon" onclick={on_edit} title="Editar">
                                                            { "✎" }
                                                        </button>
                                                        <button class="btn-icon danger" onclick={on_del} title="Excluir">
                                                            { "✕" }
                                                        </button>
                                                    </div>
                                                </td>
                                            </tr>
                                        }
                                    })}
                                </tbody>
                            </table>
                        </div>

                        // Paginação
                        <div class="pagination">
                            <span class="pagination-info">
                                { format!(
                                    "Página {} de {} — {} itens no total",
                                    pd.number + 1,
                                    pd.total_pages,
                                    pd.total_elements
                                )}
                            </span>
                            <div class="pagination-controls">
                                <button
                                    class="btn btn-secondary btn-sm"
                                    onclick={pagina_anterior}
                                    disabled={pd.number == 0}
                                >
                                    { "← Anterior" }
                                </button>
                                <button
                                    class="btn btn-secondary btn-sm"
                                    onclick={proxima_pagina}
                                    disabled={pd.number + 1 >= pd.total_pages}
                                >
                                    { "Próxima →" }
                                </button>
                            </div>
                        </div>
                    }
                }

            </div>

            // ── Modais ──
            {
                match &modal_state {
                    ModalState::Criar => html! {
                        <ModalForm
                            titulo="Novo Contato"
                            subtitulo="Preencha os dados do novo contato"
                            form={form_state.clone()}
                            on_change={on_form_change.clone()}
                            on_submit={ {
                                let cb = on_submit.clone();
                                Callback::from(move |_| cb.emit(MouseEvent::new("click").unwrap()))
                            } }
                            on_cancel={ {
                                let cb = fechar_modal.clone();
                                Callback::from(move |_| cb.emit(MouseEvent::new("click").unwrap()))
                            } }
                            salvando={salvando_val}
                        />
                    },
                    ModalState::Editar(contato) => html! {
                        <ModalForm
                            titulo="Editar Contato"
                            subtitulo={format!("Editando: {}", contato.nome_completo())}
                            form={form_state.clone()}
                            on_change={on_form_change.clone()}
                            on_submit={ {
                                let cb = on_submit.clone();
                                Callback::from(move |_| cb.emit(MouseEvent::new("click").unwrap()))
                            } }
                            on_cancel={ {
                                let cb = fechar_modal.clone();
                                Callback::from(move |_| cb.emit(MouseEvent::new("click").unwrap()))
                            } }
                            salvando={salvando_val}
                        />
                    },
                    ModalState::Confirmar(_, nome) => html! {
                        <ModalConfirm
                            titulo="Confirmar Exclusão"
                            mensagem={format!(
                                "Tem certeza que deseja remover permanentemente o contato \"{}\"? Esta ação não pode ser desfeita.",
                                nome
                            )}
                            on_confirmar={ {
                                let cb = on_confirmar_delete.clone();
                                Callback::from(move |_| cb.emit(MouseEvent::new("click").unwrap()))
                            } }
                            on_cancelar={ {
                                let cb = fechar_modal.clone();
                                Callback::from(move |_| cb.emit(MouseEvent::new("click").unwrap()))
                            } }
                        />
                    },
                    ModalState::Fechado => html! {},
                }
            }

            // ── Toasts ──
            <ToastContainer toasts={(*toasts).clone()} />
        </>
    }
}