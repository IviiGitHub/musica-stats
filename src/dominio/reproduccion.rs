use crate::dominio::contexto::{Contexto, Servicio};
use chrono::{DateTime, Utc};

#[derive(Debug, PartialEq, Clone)]
pub struct Reproduccion {
    servicio: Servicio,
    fecha: DateTime<Utc>,
    cancion: String,
    artista: String,
    album: Option<String>,
    ms_reproducidos: Option<u64>,
    contexto: Contexto,
}

impl Reproduccion {
    /// Recibe lo que toda fuente tiene que informar. El resto se agrega con `con_*`.
    pub fn new(servicio: Servicio, fecha: DateTime<Utc>, cancion: String, artista: String) -> Self {
        Reproduccion {
            servicio,
            fecha,
            cancion,
            artista,
            album: None,
            ms_reproducidos: None,
            contexto: Contexto::default(),
        }
    }

    pub fn con_album(mut self, album: Option<String>) -> Self {
        self.album = album;
        self
    }

    pub fn con_ms(mut self, ms: Option<u64>) -> Self {
        self.ms_reproducidos = ms;
        self
    }

    pub fn con_contexto(mut self, contexto: Contexto) -> Self {
        self.contexto = contexto;
        self
    }

    pub fn servicio(&self) -> Servicio {
        self.servicio
    }
    pub fn fecha(&self) -> DateTime<Utc> {
        self.fecha
    }
    pub fn cancion(&self) -> &str {
        &self.cancion
    }
    pub fn artista(&self) -> &str {
        &self.artista
    }
    pub fn album(&self) -> Option<&str> {
        self.album.as_deref()
    }
    pub fn ms_reproducidos(&self) -> Option<u64> {
        self.ms_reproducidos
    }
    pub fn contexto(&self) -> &Contexto {
        &self.contexto
    }
}
