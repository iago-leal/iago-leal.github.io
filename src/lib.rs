//! Conferência automática do portfólio.
//!
//! A página é HTML e CSS puros, em `site/`. Este crate não gera a página: só a confere,
//! com regras que os linters genéricos não cobrem. Cada regra devolve as falhas em
//! português, prontas para mostrar a quem fez a mudança.

pub mod cartoes;
pub mod semantica;
pub mod variaveis;
