use crate::dominio::contexto::Servicio;
use crate::dominio::reproduccion::Reproduccion;
use chrono::DateTime;
use serde::Deserialize;

#[derive(Deserialize)]
struct Respuesta {
    payload: Payload,
}

#[derive(Deserialize)]
struct Payload {
    listens: Vec<Escucha>,
}

#[derive(Deserialize)]
struct Escucha {
    listened_at: i64,
    track_metadata: Metadatos,
}
#[derive(Deserialize)]
struct Metadatos {
    track_name: String,
    artist_name: String,
    release_name: Option<String>,
    additional_info: Option<Adicional>,
}
#[derive(Deserialize)]
struct Adicional {
    release_artist_name: Option<String>,
    duration_ms: Option<u64>,
}

pub fn importar(json: &str) -> Result<Vec<Reproduccion>, serde_json::Error> {
    let respuesta: Respuesta = serde_json::from_str(json)?;
    let reproducciones = respuesta
        .payload
        .listens
        .into_iter()
        .filter_map(|e| {
            let fecha = DateTime::from_timestamp(e.listened_at, 0)?;
            let datos = e.track_metadata;
            let ms = datos.additional_info.as_ref().and_then(|a| a.duration_ms);
            let artista = datos
                .additional_info
                .and_then(|a| a.release_artist_name)
                .unwrap_or(datos.artist_name);
            Some(
                Reproduccion::new(Servicio::Spotify, fecha, datos.track_name, artista)
                    .con_album(datos.release_name)
                    .con_ms(ms),
            )
        })
        .collect();
    Ok(reproducciones)
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn importa_una_escucha_completa() {
        let json = r#"{"payload":{"count":1,"listens":[{"listened_at":1700000000,
            "track_metadata":{"track_name":"Tema","artist_name":"Artista, Invitado",
            "release_name":"Disco","additional_info":{"release_artist_name":"Artista",
            "duration_ms":180400,"isrc":"XX"}}}]}}"#;

        let r = &importar(json).unwrap()[0];

        assert_eq!(r.cancion(), "Tema");
        assert_eq!(r.artista(), "Artista");
        assert_eq!(r.album(), Some("Disco"));
        assert_eq!(r.ms_reproducidos(), Some(180_400));
        assert_eq!(r.fecha().timestamp(), 1_700_000_000);
    }

    #[test]
    fn sin_datos_opcionales_usa_el_artista_de_la_pista() {
        let json = r#"{"payload":{"listens":[{"listened_at":1700000000,
            "track_metadata":{"track_name":"Tema","artist_name":"Artista"}}]}}"#;

        let r = &importar(json).unwrap()[0];

        assert_eq!(r.artista(), "Artista");
        assert_eq!(r.album(), None);
        assert_eq!(r.ms_reproducidos(), None);
    }
}
