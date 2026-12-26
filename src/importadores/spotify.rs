use crate::{dominio::reproduccion::Reproduccion, importadores::error::ErrorImportacion};
use chrono::{DateTime, Utc};
use serde::Deserialize;
use std::path::Path;

#[derive(Deserialize)]
struct RegistroSpotify {
    ts: DateTime<Utc>,
    ms_played: u64,
    master_metadata_track_name: Option<String>,
    master_metadata_album_artist_name: Option<String>,
}
pub fn importar(json: &str) -> Result<Vec<Reproduccion>, serde_json::Error> {
    let registros: Vec<RegistroSpotify> = serde_json::from_str(json)?;

    let reproducciones = registros
        .into_iter()
        .filter_map(|r| {
            let cancion = r.master_metadata_track_name?;
            let artista = r.master_metadata_album_artist_name?;
            Some(Reproduccion::new(r.ts, r.ms_played, cancion, artista))
        })
        .collect();
    Ok(reproducciones)
}
pub fn importar_archivo(ruta: &Path) -> Result<Vec<Reproduccion>, ErrorImportacion> {
    let texto = std::fs::read_to_string(ruta)?;
    let reproducciones = importar(&texto)?;
    Ok(reproducciones)
}

pub fn importar_carpeta(carpeta: &Path) -> Result<Vec<Reproduccion>, ErrorImportacion> {
    let mut todas = Vec::new();
    for entrada in std::fs::read_dir(carpeta)? {
        let ruta = entrada?.path();
        if ruta.extension() == Some("json".as_ref()) {
            todas.extend(importar_archivo(&ruta)?);
        }
    }
    Ok(todas)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn importa_canciones_y_saltea_podcasts() {
        let json = r#"[
            {"ts": "2024-03-10T18:25:00Z", "ms_played": 210000, "ip_addr": "0.0.0.0",
             "master_metadata_track_name": "Tema", "master_metadata_album_artist_name": "Artista"},
            {"ts": "2024-03-10T19:00:00Z", "ms_played": 1800000,
             "master_metadata_track_name": null, "master_metadata_album_artist_name": null}
        ]"#;

        let reproducciones = importar(json).unwrap();

        assert_eq!(reproducciones.len(), 1);
    }

    #[test]
    fn archivo_inexistente_da_error_de_lectura() {
        let resultado = importar_archivo(Path::new("no_existe.json"));
        assert!(matches!(resultado, Err(ErrorImportacion::Lectura(_))));
    }

    #[test]
    fn json_roto_da_error_de_formato() {
        let ruta = std::env::temp_dir().join("musica_stats_roto.json");
        std::fs::write(&ruta, "esto no es json").unwrap();

        let resultado = importar_archivo(&ruta);
        assert!(matches!(resultado, Err(ErrorImportacion::Formato(_))));
    }

    #[test]
    fn importa_todos_los_json_de_una_carpeta() {
        let carpeta = std::env::temp_dir().join("musica_stats_carpeta");
        std::fs::create_dir_all(&carpeta).unwrap();

        let registro = r#"[{"ts":"2025-01-01T12:00:00Z","ms_played":1000,
        "master_metadata_track_name":"Tema",
        "master_metadata_album_artist_name":"Artista"}]"#;
        std::fs::write(carpeta.join("uno.json"), registro).unwrap();
        std::fs::write(carpeta.join("dos.json"), registro).unwrap();
        std::fs::write(carpeta.join("leeme.txt"), "esto se ignora").unwrap();

        let reproducciones = importar_carpeta(&carpeta).unwrap();

        assert_eq!(reproducciones.len(), 2);
    }
}
