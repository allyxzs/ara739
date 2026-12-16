//! ARA 739 · Emulador de Dispositivos — celulares e tablets virtuais
//! para testar sem hardware. Local e privado, zero crates externas.

pub mod grafico;
pub mod json;
pub mod nucleo;
pub mod web;

pub const NOME: &str = "ARA 739 · Emulador de Dispositivos";
pub const VERSAO: &str = env!("CARGO_PKG_VERSION");
pub const PORTA: u16 = 7390;
