pub mod error;
pub mod filas;
pub mod memoria;
pub mod sqlite;

use crate::{dominio::reproduccion::Reproduccion, repositorio::error::ErrorRepositorio};

pub trait Repositorio {
    fn guardar(&mut self, nuevas: Vec<Reproduccion>) -> Result<(), ErrorRepositorio>;
    fn cargar(&mut self) -> Result<Vec<Reproduccion>, ErrorRepositorio>;
}
