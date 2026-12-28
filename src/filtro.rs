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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dominio::contexto::{Contexto, Servicio};

    fn escucha(
        fecha: &str,
        plataforma: Option<Plataforma>,
        salteada: Option<bool>,
    ) -> Reproduccion {
        Reproduccion::new(
            Servicio::Spotify,
            fecha.parse().unwrap(),
            "Tema".to_string(),
            "Artista".to_string(),
        )
        .con_contexto(Contexto {
            plataforma,
            salteada,
            ..Contexto::default()
        })
    }

    #[test]
    fn sin_criterios_pasa_todo() {
        let r = escucha("2025-01-01T00:00:00Z", None, None);
        assert!(Filtro::default().coincide(&r));
    }

    #[test]
    fn combina_todos_los_criterios() {
        let filtro = Filtro {
            anio: Some(2025),
            plataforma: Some(Plataforma::Celular),
            solo_salteadas: true,
        };
        let celular = Some(Plataforma::Celular);
        let fecha = "2025-06-01T00:00:00Z";

        assert!(filtro.coincide(&escucha(fecha, celular, Some(true))));
        assert!(!filtro.coincide(&escucha("2024-06-01T00:00:00Z", celular, Some(true))));
        assert!(!filtro.coincide(&escucha(fecha, Some(Plataforma::Computadora), Some(true))));
        assert!(!filtro.coincide(&escucha(fecha, None, Some(true))));
        assert!(!filtro.coincide(&escucha(fecha, celular, Some(false))));
        assert!(!filtro.coincide(&escucha(fecha, celular, None)));
    }
}
