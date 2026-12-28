use crate::dominio::contexto::{Contexto, Fin, Inicio, Plataforma, Servicio};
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
    master_metadata_album_album_name: Option<String>,
    spotify_track_uri: Option<String>,
    platform: Option<String>,
    conn_country: Option<String>,
    reason_start: Option<String>,
    reason_end: Option<String>,
    shuffle: Option<bool>,
    skipped: Option<bool>,
    offline: Option<bool>,
    incognito_mode: Option<bool>,
}

// Traducciones de las palabras de Spotify al estándar de la app.

fn traducir_inicio(texto: &str) -> Inicio {
    match texto {
        "clickrow" | "playbtn" => Inicio::Elegida,
        "trackdone" => Inicio::Automatica,
        "fwdbtn" | "backbtn" => Inicio::Salto,
        _ => Inicio::Otro,
    }
}

fn traducir_fin(texto: &str) -> Fin {
    match texto {
        // sonó hasta el final
        "trackdone" => Fin::Completa,
        // botón "siguiente"
        "fwdbtn" => Fin::Salteada,
        // se cortó por otra cosa: elegir otro tema, volver atrás, cierre, error o control remoto
        "endplay"
        | "backbtn"
        | "logout"
        | "unexpected-exit"
        | "unexpected-exit-while-paused"
        | "remote"
        | "trackerror" => Fin::Interrumpida,
        // "unknown", cambios entre video y audio y valores nuevos
        _ => Fin::Otro,
    }
}

// TODO (tuyo): `platform` trae texto largo (sistema, versión, modelo).
// Empieza con: windows, android, linux, partner, unknown, cast, playstation
// (puede venir con mayúsculas).
fn traducir_plataforma(texto: &str) -> Plataforma {
    let texto = texto.to_lowercase(); // "Android OS 14" → "android os 14"
    if texto.starts_with("android") || texto.starts_with("ios") {
        Plataforma::Celular
    } else if texto.starts_with("windows")
        || texto.starts_with("linux")
        || texto.starts_with("os x")
        || texto.starts_with("osx")
    {
        Plataforma::Computadora
    } else {
        Plataforma::Otra
    }
}
pub fn importar(json: &str) -> Result<Vec<Reproduccion>, serde_json::Error> {
    let registros: Vec<RegistroSpotify> = serde_json::from_str(json)?;

    let reproducciones = registros
        .into_iter()
        .filter_map(|r| {
            let cancion = r.master_metadata_track_name?;
            let artista = r.master_metadata_album_artist_name?;
            let contexto = Contexto {
                id_externo: r.spotify_track_uri,
                plataforma: r.platform.as_deref().map(traducir_plataforma),
                pais: r.conn_country,
                inicio: r.reason_start.as_deref().map(traducir_inicio),
                fin: r.reason_end.as_deref().map(traducir_fin),
                aleatorio: r.shuffle,
                salteada: r.skipped,
                sin_conexion: r.offline,
                privada: r.incognito_mode,
            };
            Some(
                Reproduccion::new(Servicio::Spotify, r.ts, cancion, artista)
                    .con_album(r.master_metadata_album_album_name)
                    .con_ms(Some(r.ms_played))
                    .con_contexto(contexto),
            )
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

    #[test]
    fn traduce_los_campos_opcionales() {
        let json = r#"[{"ts":"2025-01-01T12:00:00Z","ms_played":1000,
            "master_metadata_track_name":"Tema",
            "master_metadata_album_artist_name":"Artista",
            "master_metadata_album_album_name":"Disco",
            "reason_start":"clickrow","shuffle":true,"offline":null}]"#;

        let r = &importar(json).unwrap()[0];

        assert_eq!(r.album(), Some("Disco"));
        assert_eq!(r.contexto().inicio, Some(Inicio::Elegida));
        assert_eq!(r.contexto().aleatorio, Some(true));
        assert_eq!(r.contexto().sin_conexion, None);
    }

    #[test]
    fn traduce_el_fin() {
        assert_eq!(traducir_fin("trackdone"), Fin::Completa);
        assert_eq!(traducir_fin("fwdbtn"), Fin::Salteada);
        assert_eq!(traducir_fin("endplay"), Fin::Interrumpida);
        assert_eq!(traducir_fin("algo-nuevo"), Fin::Otro);
    }

    #[test]
    #[ignore = "completar traducir_plataforma y sacar esta línea"]
    fn traduce_la_plataforma() {
        assert_eq!(
            traducir_plataforma("Android OS 14 API 34"),
            Plataforma::Celular
        );
        assert_eq!(traducir_plataforma("windows"), Plataforma::Computadora);
        assert_eq!(traducir_plataforma("Linux x86_64"), Plataforma::Computadora);
        assert_eq!(traducir_plataforma("cast"), Plataforma::Otra);
    }
}
