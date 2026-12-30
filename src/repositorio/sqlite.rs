use crate::dominio::reproduccion::Reproduccion;
use crate::repositorio::error::ErrorRepositorio;
use crate::repositorio::filas::Fila;
use crate::repositorio::{Repositorio, filas::NuevaFila};
use crate::schema::reproducciones;
use diesel::prelude::*;
use diesel::sqlite::SqliteConnection;
use diesel_migrations::{EmbeddedMigrations, MigrationHarness, embed_migrations};

const MIGRACIONES: EmbeddedMigrations = embed_migrations!();

pub struct RepositorioSqlite {
    conexion: SqliteConnection,
}

impl RepositorioSqlite {
    pub fn abrir(ruta: &str) -> Result<Self, ErrorRepositorio> {
        let mut conexion = SqliteConnection::establish(ruta).map_err(ErrorRepositorio::Conexion)?;
        conexion
            .run_pending_migrations(MIGRACIONES)
            .map_err(ErrorRepositorio::Migracion)?;
        Ok(Self { conexion })
    }
}

impl Repositorio for RepositorioSqlite {
    fn guardar(&mut self, nuevas: Vec<Reproduccion>) -> Result<(), ErrorRepositorio> {
        self.conexion.transaction(|conn| {
            for r in nuevas {
                let fila = NuevaFila::from(r);
                diesel::insert_or_ignore_into(reproducciones::table)
                    .values(fila)
                    .execute(conn)?;
            }
            Ok(())
        })
    }
    fn cargar(&mut self) -> Result<Vec<Reproduccion>, ErrorRepositorio> {
        let filas = reproducciones::table
            .order(reproducciones::fecha)
            .select(Fila::as_select())
            .load(&mut self.conexion)?;

        Ok(filas.into_iter().map(Reproduccion::from).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dominio::contexto::Servicio;
    use chrono::DateTime;

    fn escucha(segundos: i64, cancion: &str) -> Reproduccion {
        Reproduccion::new(
            Servicio::Spotify,
            DateTime::from_timestamp(segundos, 0).unwrap(),
            cancion.to_string(),
            "Artista".to_string(),
        )
        .con_ms(Some(1000))
    }

    #[test]
    fn guarda_y_carga_sin_duplicar() {
        let mut repo = RepositorioSqlite::abrir(":memory:").unwrap();

        repo.guardar(vec![escucha(2, "B"), escucha(1, "A")])
            .unwrap();
        repo.guardar(vec![escucha(2, "B"), escucha(3, "C")])
            .unwrap();

        assert_eq!(
            repo.cargar().unwrap(),
            [escucha(1, "A"), escucha(2, "B"), escucha(3, "C")]
        );
    }
}
