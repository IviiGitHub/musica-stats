use crate::{dominio::reproduccion::Reproduccion, schema::reproducciones};
use chrono::NaiveDateTime;
use diesel::prelude::*;

pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

pub mod dominio;
pub mod importadores;
pub mod ranking;
pub mod repositorio;
pub mod schema;

#[derive(Insertable)]
#[diesel(table_name = reproducciones)]
pub struct NuevaFila {
    pub fecha: NaiveDateTime,
    pub ms_reproducidos: i64,
    pub cancion: String,
    pub artista: String,
}
impl From<Reproduccion> for NuevaFila {
    fn from(r: Reproduccion) -> Self {
        NuevaFila {
            fecha: r.fecha().naive_utc(),
            ms_reproducidos: r.ms_reproducidos() as i64,
            cancion: r.cancion().to_string(),
            artista: r.artista().to_string(),
        }
    }
}

#[derive(Queryable, Selectable)]
#[diesel(table_name = reproducciones)]
pub struct Fila {
    pub fecha: NaiveDateTime,
    pub ms_reproducidos: i64,
    pub cancion: String,
    pub artista: String,
}
impl From<Fila> for Reproduccion {
    fn from(f: Fila) -> Self {
        Reproduccion::new(
            f.fecha.and_utc(),
            f.ms_reproducidos as u64,
            f.cancion,
            f.artista,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
