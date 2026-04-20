pub mod api;
pub mod models;
pub mod components;
pub mod pages;

use yew::prelude::*;
use yew_router::prelude::*;

use pages::contatos::ContatosPage;
use pages::dashboard::DashboardPage;

// ============================================================
// Rotas da aplicação
// ============================================================
#[derive(Clone, Routable, PartialEq)]
pub enum Route {
    #[at("/")]
    Dashboard,
    #[at("/contatos")]
    Contatos,
    #[not_found]
    #[at("/404")]
    NotFound,
}

pub fn switch(routes: Route) -> Html {
    match routes {
        Route::Dashboard => html! { <DashboardPage /> },
        Route::Contatos  => html! { <ContatosPage /> },
        Route::NotFound  => html! { <h1>{ "404 — Página não encontrada" }</h1> },
    }
}

// ============================================================
// Root App Component
// ============================================================
#[function_component(App)]
pub fn app() -> Html { // Adicionado 'pub' para que o main.rs consiga enxergar
    html! {
        <BrowserRouter>
            <div class="app-shell">
                <Sidebar />
                <main class="main-content">
                    <Switch<Route> render={switch} />
                </main>
            </div>
        </BrowserRouter>
    }
}

// ============================================================
// Sidebar Component
// ============================================================
#[function_component(Sidebar)]
fn sidebar() -> Html {
    let navigator = use_navigator().unwrap();
    let current = use_route::<Route>().unwrap_or(Route::Dashboard);

    let go_dashboard = {
        let nav = navigator.clone();
        Callback::from(move |_| nav.push(&Route::Dashboard))
    };

    let go_contatos = {
        let nav = navigator.clone();
        Callback::from(move |_| nav.push(&Route::Contatos))
    };

    html! {
        <aside class="sidebar">
            <div class="sidebar-logo">
                <h1>{ "Agenda" }</h1>

            </div>

            <nav class="sidebar-nav">
                <div class="nav-label">{ "Menu" }</div>

                <button
                    class={classes!("nav-item", (current == Route::Dashboard).then_some("active"))}
                    onclick={go_dashboard}
                >
                    <span class="icon">{ "◈" }</span>
                    { "Dashboard" }
                </button>

                <button
                    class={classes!("nav-item", (current == Route::Contatos).then_some("active"))}
                    onclick={go_contatos}
                >
                    <span class="icon">{ "◎" }</span>
                    { "Contatos" }
                </button>
            </nav>

            <div class="sidebar-footer">
                <p>{ "agenda-frontend v1.0.0" }</p>
                <p>{ "Rust + Yew + WASM" }</p>
            </div>
        </aside>
    }
}