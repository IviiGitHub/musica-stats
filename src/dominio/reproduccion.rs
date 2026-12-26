use chrono::{DateTime, Utc};

#[derive(Debug, PartialEq, Clone)]
pub struct Reproduccion {
    fecha: DateTime<Utc>,
    ms_reproducidos: u64,
    cancion: String,
    artista: String,
}
impl Reproduccion {
    pub fn new(
        fecha: DateTime<Utc>,
        ms_reproducidos: u64,
        cancion: String,
        artista: String,
    ) -> Self {
        Reproduccion {
            fecha,
            ms_reproducidos,
            cancion,
            artista,
        }
    }
    pub fn artista(&self) -> &str {
        &self.artista
    }
    pub fn ms_reproducidos(&self) -> u64 {
        self.ms_reproducidos
    }
    pub fn fecha(&self) -> DateTime<Utc> {
        self.fecha
    }
    pub fn cancion(&self) -> &str {
        &self.cancion
    }
}
