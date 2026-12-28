use crate::dominio::reproduccion::Reproduccion;
use crate::repositorio::Repositorio;
use crate::repositorio::error::ErrorRepositorio;

#[derive(Default)]
pub struct RepositorioMemoria {
    reproducciones: Vec<Reproduccion>,
}

impl Repositorio for RepositorioMemoria {
    fn cargar(&mut self) -> Result<Vec<Reproduccion>, ErrorRepositorio> {
        Ok(self.reproducciones.clone())
    }
    fn guardar(&mut self, nuevas: Vec<Reproduccion>) -> Result<(), ErrorRepositorio> {
        for r in nuevas {
            if !self.reproducciones.contains(&r) {
                self.reproducciones.push(r);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dominio::contexto::Servicio;
    use chrono::DateTime;

    fn escucha(cancion: &str) -> Reproduccion {
        Reproduccion::new(
            Servicio::Spotify,
            DateTime::default(),
            cancion.to_string(),
            "Artista".to_string(),
        )
        .con_ms(Some(1000))
    }

    #[test]
    fn guardar_no_duplica_lo_que_ya_estaba() {
        let mut repo = RepositorioMemoria::default();

        repo.guardar(vec![escucha("A"), escucha("B")]).unwrap();
        repo.guardar(vec![escucha("B"), escucha("C")]).unwrap();

        assert_eq!(
            repo.cargar().unwrap(),
            [escucha("A"), escucha("B"), escucha("C")]
        );
    }
}
