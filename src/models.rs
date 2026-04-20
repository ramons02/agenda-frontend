use serde::{Deserialize, Serialize};

// ============================================================
// Categoria do Contato
// ============================================================
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "UPPERCASE")]
pub enum Categoria {
    #[default]
    Pessoal,
    Trabalho,
    Familia,
    Amigo,
    Outro,
}

impl Categoria {
    pub fn label(&self) -> &str {
        match self {
            Categoria::Pessoal  => "Pessoal",
            Categoria::Trabalho => "Trabalho",
            Categoria::Familia  => "Família",
            Categoria::Amigo    => "Amigo",
            Categoria::Outro    => "Outro",
        }
    }

    pub fn css_class(&self) -> &str {
        match self {
            Categoria::Pessoal  => "badge badge-pessoal",
            Categoria::Trabalho => "badge badge-trabalho",
            Categoria::Familia  => "badge badge-familia",
            Categoria::Amigo    => "badge badge-amigo",
            Categoria::Outro    => "badge badge-outro",
        }
    }

    pub fn all() -> Vec<Categoria> {
        vec![
            Categoria::Pessoal,
            Categoria::Trabalho,
            Categoria::Familia,
            Categoria::Amigo,
            Categoria::Outro,
        ]
    }

    pub fn avatar_color(&self) -> &str {
        match self {
            Categoria::Pessoal  => "#1D4ED8",
            Categoria::Trabalho => "#C4521A",
            Categoria::Familia  => "#2D6A4F",
            Categoria::Amigo    => "#854D0E",
            Categoria::Outro    => "#4B5563",
        }
    }
}

// ============================================================
// Contato — modelo principal
// ============================================================
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Contato {
    pub id: u64,
    pub nome: String,
    pub sobrenome: Option<String>,
    pub nome_completo: Option<String>,
    pub email: Option<String>,
    pub telefone: Option<String>,
    pub celular: Option<String>,
    pub data_nascimento: Option<String>,
    pub endereco: Option<String>,
    pub cidade: Option<String>,
    pub estado: Option<String>,
    pub cep: Option<String>,
    pub categoria: Categoria,
    pub observacoes: Option<String>,
    pub ativo: bool,
    pub criado_em: Option<String>,
    pub atualizado_em: Option<String>,
}

impl Contato {
    pub fn nome_completo(&self) -> String {
        self.nome_completo
            .clone()
            .unwrap_or_else(|| self.nome.clone())
    }

    pub fn iniciais(&self) -> String {
        let nome = &self.nome;
        let sob = self.sobrenome.as_deref().unwrap_or("");
        let n = nome.chars().next().unwrap_or('?');
        let s = sob.chars().next();
        match s {
            Some(c) => format!("{}{}", n, c),
            None    => format!("{}", n),
        }
    }
}

// ============================================================
// Formulário de criação/edição
// ============================================================
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContatoForm {
    pub nome: String,
    pub sobrenome: String,
    pub email: String,
    pub telefone: String,
    pub celular: String,
    pub data_nascimento: String,
    pub endereco: String,
    pub cidade: String,
    pub estado: String,
    pub cep: String,
    pub categoria: Categoria,
    pub observacoes: String,
    pub ativo: bool,
}

impl ContatoForm {
    pub fn from_contato(c: &Contato) -> Self {
        Self {
            nome:            c.nome.clone(),
            sobrenome:       c.sobrenome.clone().unwrap_or_default(),
            email:           c.email.clone().unwrap_or_default(),
            telefone:        c.telefone.clone().unwrap_or_default(),
            celular:         c.celular.clone().unwrap_or_default(),
            data_nascimento: c.data_nascimento.clone().unwrap_or_default(),
            endereco:        c.endereco.clone().unwrap_or_default(),
            cidade:          c.cidade.clone().unwrap_or_default(),
            estado:          c.estado.clone().unwrap_or_default(),
            cep:             c.cep.clone().unwrap_or_default(),
            categoria:       c.categoria.clone(),
            observacoes:     c.observacoes.clone().unwrap_or_default(),
            ativo:           c.ativo,
        }
    }
}

// ============================================================
// Resposta paginada da API
// ============================================================
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaginaContatos {
    pub content: Vec<Contato>,
    pub total_elements: u64,
    pub total_pages: u64,
    pub number: u64,
    pub size: u64,
}

// ============================================================
// Estatísticas
// ============================================================
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Stats {
    pub total_ativos: u64,
}
