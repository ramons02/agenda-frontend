
# Agenda Web — Front-end

Interface web moderna desenvolvida em **Rust** utilizando **WebAssembly (WASM)**. O projeto consome a API do back-end para gerenciar contatos em tempo real, oferecendo uma experiência rápida e segura.

## Tecnologias
* **Rust**
* **Yew Framework** (Componentização baseada em Rust)
* **Trunk** (Build tool e servidor para WASM)
* **Yew Router** (Gerenciamento de rotas)
* **Web-sys / Gloo** (Interação com APIs do navegador)

## Funcionalidades
* **Dashboard:** Visão geral da aplicação.
* **Gestão de Contatos:** Listagem dinâmica com busca e filtros.
* **Guia Rápido:** Visualização detalhada de informações ao clicar no contato.
* **Interface Responsiva:** Design limpo focado na usabilidade.

##Como rodar o projeto
1. Adicione o target WebAssembly ao seu Rust:
   ```bash
   rustup target add wasm32-unknown-unknown
Instale o Trunk:

Bash
cargo install trunk
Na pasta do projeto, inicie o servidor:

Bash
trunk serve
Acesse no seu navegador em http://localhost:3000.

Desenvolvido por Ramon Silva durante os estudos de sistemas para gestão de contatos.
