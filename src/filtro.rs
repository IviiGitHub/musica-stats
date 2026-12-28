use crate::dominio::contexto::Plataforma;
use crate::dominio::reproduccion::Reproduccion;
use chrono::Datelike;

#[derive(Default)]
pub struct Filtro {
    pub anio: Option<i32>,
    pub plataforma: Option<Plataforma>,
    pub solo_salteadas: bool,
}

impl Filtro {
    pub fn coincide(&self, r: &Reproduccion) -> bool {
        if let Some(anio) = self.anio
            && r.fecha().year() != anio
        {
            return false;
        }
        if let Some(plataforma) = self.plataforma
            && r.contexto().plataforma != Some(plataforma)
        {
            return false;
        }
        if self.solo_salteadas && r.contexto().salteada != Some(true) {
            return false;
        }
        true
    }
}
