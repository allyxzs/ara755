//! ARA 755 · Gravador de APIs — tráfego gravado e reproduzido, 100% local.
//!
//! Grava "fitas" de requisições/respostas em JSON, mascara segredos
//! (cabeçalhos e campos sensíveis), reproduz a fita contra uma gravação
//! atual e aponta divergências de status, corpo e cabeçalhos. Nenhuma
//! crate externa, nenhuma rede (o servidor escuta apenas em 127.0.0.1:7550).

pub mod exemplo;
pub mod grafico;
pub mod json;
pub mod nucleo;
pub mod web;
