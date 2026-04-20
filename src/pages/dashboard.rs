use yew::prelude::*;
use wasm_bindgen_futures::spawn_local;
use crate::api;
use crate::models::Stats;

#[function_component(DashboardPage)]
pub fn dashboard_page() -> Html {
    let stats = use_state(|| None::<Stats>);
    let erro  = use_state(|| None::<String>);

    // Carregar stats ao montar
    {
        let stats = stats.clone();
        let erro  = erro.clone();
        use_effect_with((), move |_| {
            spawn_local(async move {
                match api::buscar_stats().await {
                    Ok(s)  => stats.set(Some(s)),
                    Err(e) => erro.set(Some(e)),
                }
            });
            || ()
        });
    }

    html! {
        <>
            <div class="page-header">
                <div class="page-header-left">
                    <h2>{ "Dashboard" }</h2>
                    <p>{ "Visão geral da sua agenda" }</p>
                </div>
            </div>

            <div class="page-body">

                if let Some(e) = (*erro).clone() {
                    <div style="background: var(--red-bg); color: var(--red); padding: 16px; border-radius: 6px; margin-bottom: 24px; font-size: 14px;">
                        { format!("Erro ao carregar: {} — Verifique se o backend está rodando em localhost:8080", e) }
                    </div>
                }

                // Stats cards
                <div class="stats-row">
                    <div class="stat-card">
                        <div class="stat-label">{ "Contatos Ativos" }</div>
                        <div class="stat-value">
                            if let Some(s) = (*stats).clone() {
                                { s.total_ativos.to_string() }
                            } else {
                                { "—" }
                            }
                        </div>
                        <div class="stat-sub">{ "na agenda" }</div>
                    </div>

                    <div class="stat-card">
                        <div class="stat-label">{ "Categorias" }</div>
                        <div class="stat-value">{ "5" }</div>
                        <div class="stat-sub">{ "tipos disponíveis" }</div>
                    </div>

                    <div class="stat-card">
                        <div class="stat-label">{ "Backend" }</div>
                        <div class="stat-value" style="font-size: 22px; padding-top: 4px;">
                            if (*stats).is_some() {
                                <span style="color: var(--green);">{ "● Online" }</span>
                            } else {
                                <span style="color: var(--red);">{ "● Offline" }</span>
                            }
                        </div>
                        <div class="stat-sub">{ "Spring Boot :8080" }</div>
                    </div>

                    <div class="stat-card">
                        <div class="stat-label">{ "Frontend" }</div>
                        <div class="stat-value" style="font-size: 22px; padding-top: 4px;">
                            <span style="color: var(--green);">{ "● Online" }</span>
                        </div>
                        <div class="stat-sub">{ "Rust + WASM :3000" }</div>
                    </div>
                </div>

                // Info arquitetura
                <div style="display: grid; grid-template-columns: 1fr 1fr; gap: 20px; margin-top: 8px;">
                    <div style="background: var(--bg-card); border: 1px solid var(--border); border-radius: 8px; padding: 28px;">
                        <div style="font-family: 'DM Mono', monospace; font-size: 10px; letter-spacing: 2px; color: var(--ink-faint); margin-bottom: 16px; text-transform: uppercase;">
                            { "Stack Backend" }
                        </div>
                        <div style="display: flex; flex-direction: column; gap: 10px;">
                            { stack_item("Spring Boot 3.2", "Framework principal", "#6DB33F") }
                            { stack_item("PostgreSQL / H2", "Banco de dados", "#336791") }
                            { stack_item("Spring Data JPA", "Persistência ORM", "#59B3EB") }
                            { stack_item("Lombok", "Redução de boilerplate", "#E31D3A") }
                            { stack_item("Bean Validation", "Validação de dados", "#F89820") }
                        </div>
                    </div>

                    <div style="background: var(--bg-card); border: 1px solid var(--border); border-radius: 8px; padding: 28px;">
                        <div style="font-family: 'DM Mono', monospace; font-size: 10px; letter-spacing: 2px; color: var(--ink-faint); margin-bottom: 16px; text-transform: uppercase;">
                            { "Stack Frontend" }
                        </div>
                        <div style="display: flex; flex-direction: column; gap: 10px;">
                            { stack_item("Rust 2021 Edition", "Linguagem principal", "#CE422B") }
                            { stack_item("Yew 0.21", "Framework web reativo", "#E34F26") }
                            { stack_item("WebAssembly", "Compilação target", "#654FF0") }
                            { stack_item("Trunk", "Bundler / dev server", "#FFAC33") }
                            { stack_item("gloo-net", "HTTP client async", "#00ADD8") }
                        </div>
                    </div>
                </div>

                // API Endpoints
                <div style="background: var(--ink); border-radius: 8px; padding: 28px; margin-top: 20px;">
                    <div style="font-family: 'DM Mono', monospace; font-size: 10px; letter-spacing: 2px; color: rgba(255,255,255,.35); margin-bottom: 16px; text-transform: uppercase;">
                        { "REST API — Endpoints" }
                    </div>
                    <div style="display: flex; flex-direction: column; gap: 8px;">
                        { endpoint("POST",   "/api/v1/contatos",                "Criar contato",          "#2D6A4F") }
                        { endpoint("GET",    "/api/v1/contatos",                "Listar (paginado)",       "#1D4ED8") }
                        { endpoint("GET",    "/api/v1/contatos/{id}",           "Buscar por ID",           "#1D4ED8") }
                        { endpoint("GET",    "/api/v1/contatos/categoria/{c}",  "Filtrar por categoria",   "#1D4ED8") }
                        { endpoint("PUT",    "/api/v1/contatos/{id}",           "Atualizar contato",       "#854D0E") }
                        { endpoint("PATCH",  "/api/v1/contatos/{id}/desativar", "Soft delete",             "#6B21A8") }
                        { endpoint("DELETE", "/api/v1/contatos/{id}",           "Remover permanente",      "#B91C1C") }
                        { endpoint("GET",    "/api/v1/contatos/stats",          "Estatísticas",            "#1D4ED8") }
                    </div>
                </div>

            </div>
        </>
    }
}

fn stack_item(nome: &str, desc: &str, cor: &str) -> Html {
    html! {
        <div style="display: flex; align-items: center; gap: 12px;">
            <div style={format!("width: 8px; height: 8px; border-radius: 50%; background: {}; flex-shrink: 0;", cor)}></div>
            <div>
                <div style="font-size: 13px; font-weight: 500; color: var(--ink);">{ nome }</div>
                <div style="font-size: 11px; color: var(--ink-muted);">{ desc }</div>
            </div>
        </div>
    }
}

fn endpoint(metodo: &str, path: &str, descricao: &str, cor: &str) -> Html {
    html! {
        <div style="display: flex; align-items: center; gap: 16px; padding: 8px 12px; background: rgba(255,255,255,.04); border-radius: 4px;">
            <span style={format!("font-family: 'DM Mono', monospace; font-size: 10px; font-weight: 600; color: {}; min-width: 52px;", cor)}>
                { metodo }
            </span>
            <span style="font-family: 'DM Mono', monospace; font-size: 12px; color: rgba(255,255,255,.75); flex: 1;">
                { path }
            </span>
            <span style="font-size: 12px; color: rgba(255,255,255,.4);">
                { descricao }
            </span>
        </div>
    }
}
