use crate::dominio::reproduccion::Reproduccion;
use crate::repositorio::Repositorio;

#[derive(Default)]
pub struct RepositorioMemoria {
    reproducciones: Vec<Reproduccion>,
}

impl Repositorio for RepositorioMemoria {
    fn cargar(&self) -> &[Reproduccion] {
        &self.reproducciones
    }
    fn guardar(&mut self, nuevas: Vec<Reproduccion>) {
        for r in nuevas{
            if !self.reproducciones.contains(&r){
                self.reproducciones.push(r);
            }
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use chrono::DateTime;

    fn escucha(cancion: &str) -> Reproduccion {
        Reproduccion::new(
            DateTime::default(),
            1000,
            cancion.to_string(),
            "Artista".to_string(),
        )
    }

    #[test]
    fn guardar_no_duplica_lo_que_ya_estaba() {
        let mut repo = RepositorioMemoria::default();

        repo.guardar(vec![escucha("A"), escucha("B")]);
        repo.guardar(vec![escucha("B"), escucha("C")]);

        assert_eq!(
            repo.cargar(),
            [escucha("A"), escucha("B"), escucha("C")]
        );
    }
}