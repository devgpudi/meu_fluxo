//! Núcleo local do Meu Fluxo.
//!
//! Todo o processamento é feito localmente, com regras determinísticas,
//! sem qualquer dependência de rede, serviços externos ou inteligência artificial.

pub mod db;
pub mod error;
pub mod models;
pub mod repositories;
pub mod services;
pub mod utils;

pub use error::{CoreError, Result};
