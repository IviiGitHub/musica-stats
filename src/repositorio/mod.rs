use crate::dominio::reproduccion::Reproduccion;
pub mod memoria;

pub trait Repositorio {
    fn guardar(&mut self, nuevas: Vec<Reproduccion>);
    fn cargar(&self) -> &[Reproduccion];
}
