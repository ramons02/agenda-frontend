use gloo_net::http::Request;
use crate::models::{Contato, ContatoForm, PaginaContatos, Stats};

const API_BASE: &str = "http://localhost:8080/api/v1";

// ============================================================
// Resultado genérico da API
// ============================================================
pub type ApiResult<T> = Result<T, String>;

fn api_url(path: &str) -> String {
    format!("{}{}", API_BASE, path)
}

// ============================================================
// GET /contatos — Listar paginado com busca opcional
// ============================================================
pub async fn listar_contatos(
    pagina: u32,
    tamanho: u32,
    busca: Option<&str>,
) -> ApiResult<PaginaContatos> {
    let mut url = format!(
        "{}/contatos?pagina={}&tamanho={}",
        API_BASE, pagina, tamanho
    );

    if let Some(termo) = busca {
        if !termo.is_empty() {
            url.push_str(&format!("&busca={}", termo));
        }
    }

    let resp = Request::get(&url)
        .send()
        .await
        .map_err(|e| format!("Erro de rede: {}", e))?;

    if resp.ok() {
        resp.json::<PaginaContatos>()
            .await
            .map_err(|e| format!("Erro ao parsear resposta: {}", e))
    } else {
        Err(format!("Erro HTTP {}: ao listar contatos", resp.status()))
    }
}

// ============================================================
// GET /contatos/:id — Buscar por ID
// ============================================================
pub async fn buscar_contato(id: u64) -> ApiResult<Contato> {
    let url = api_url(&format!("/contatos/{}", id));

    let resp = Request::get(&url)
        .send()
        .await
        .map_err(|e| format!("Erro de rede: {}", e))?;

    if resp.ok() {
        resp.json::<Contato>()
            .await
            .map_err(|e| format!("Erro ao parsear resposta: {}", e))
    } else {
        Err(format!("Contato {} não encontrado", id))
    }
}

// ============================================================
// POST /contatos — Criar novo contato
// ============================================================
pub async fn criar_contato(form: &ContatoForm) -> ApiResult<Contato> {
    let body = serde_json::to_string(form)
        .map_err(|e| format!("Erro ao serializar: {}", e))?;

    let resp = Request::post(&api_url("/contatos"))
        .header("Content-Type", "application/json")
        .body(body)
        .map_err(|e| format!("Erro ao montar requisição: {}", e))?
        .send()
        .await
        .map_err(|e| format!("Erro de rede: {}", e))?;

    if resp.status() == 201 {
        resp.json::<Contato>()
            .await
            .map_err(|e| format!("Erro ao parsear resposta: {}", e))
    } else {
        let texto = resp.text().await.unwrap_or_default();
        Err(format!("Erro ao criar contato: {}", texto))
    }
}

// ============================================================
// PUT /contatos/:id — Atualizar contato
// ============================================================
pub async fn atualizar_contato(id: u64, form: &ContatoForm) -> ApiResult<Contato> {
    let body = serde_json::to_string(form)
        .map_err(|e| format!("Erro ao serializar: {}", e))?;

    let resp = Request::put(&api_url(&format!("/contatos/{}", id)))
        .header("Content-Type", "application/json")
        .body(body)
        .map_err(|e| format!("Erro ao montar requisição: {}", e))?
        .send()
        .await
        .map_err(|e| format!("Erro de rede: {}", e))?;

    if resp.ok() {
        resp.json::<Contato>()
            .await
            .map_err(|e| format!("Erro ao parsear resposta: {}", e))
    } else {
        let texto = resp.text().await.unwrap_or_default();
        Err(format!("Erro ao atualizar contato: {}", texto))
    }
}

// ============================================================
// DELETE /contatos/:id — Remover permanentemente
// ============================================================
pub async fn deletar_contato(id: u64) -> ApiResult<()> {
    let resp = Request::delete(&api_url(&format!("/contatos/{}", id)))
        .send()
        .await
        .map_err(|e| format!("Erro de rede: {}", e))?;

    if resp.status() == 204 {
        Ok(())
    } else {
        Err(format!("Erro ao deletar contato {}", id))
    }
}

// ============================================================
// GET /contatos/stats — Estatísticas
// ============================================================
pub async fn buscar_stats() -> ApiResult<Stats> {
    let resp = Request::get(&api_url("/contatos/stats"))
        .send()
        .await
        .map_err(|e| format!("Erro de rede: {}", e))?;

    if resp.ok() {
        resp.json::<Stats>()
            .await
            .map_err(|e| format!("Erro ao parsear stats: {}", e))
    } else {
        Err("Erro ao buscar estatísticas".to_string())
    }
}
