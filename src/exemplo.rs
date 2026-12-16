//! Fitas de demonstração embutidas: os mesmos arquivos de exemplo/,
//! reproduzidos de forma determinística e offline.

use crate::nucleo::{analisar_fita, reproduzir, Fita, RelatorioReplay};

pub const FITA_DEMO: &str = include_str!("../exemplo/fita.json");
pub const FITA_ATUAL_DEMO: &str = include_str!("../exemplo/fita-atual.json");

pub fn fita_demo() -> Fita {
    analisar_fita(FITA_DEMO).expect("fita de demonstração válida")
}

pub fn fita_atual_demo() -> Fita {
    analisar_fita(FITA_ATUAL_DEMO).expect("fita atual de demonstração válida")
}

pub fn replay_demo() -> RelatorioReplay {
    reproduzir(&fita_demo(), &fita_atual_demo())
}
