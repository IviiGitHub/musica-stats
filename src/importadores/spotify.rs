use chrono::{DateTime, Utc};
use serde::Deserialize;

use crate::dominio::reproduccion::Reproduccion;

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
}
