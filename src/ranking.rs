use crate::dominio::reproduccion::Reproduccion;
use chrono::{Datelike, FixedOffset, NaiveDate};
use std::collections::{BTreeMap, HashMap};

const MINIMO_MS: u64 = 30_000;

pub fn del_anio(reproducciones: &[Reproduccion], anio: i32) -> Vec<Reproduccion> {
    filtrar(reproducciones, |r| r.fecha().year() == anio)
}

pub fn es_escucha(r: &Reproduccion) -> bool {
    if let Some(ms) = r.ms_reproducidos() {
        ms >= MINIMO_MS
    } else {
        true
    }
}

pub fn salteadas(reproducciones: &[Reproduccion]) -> Vec<Reproduccion> {
    filtrar(reproducciones, |r| r.contexto().salteada == Some(true))
}

pub fn top_artistas(reproducciones: &[Reproduccion], n: usize) -> Vec<(String, u64)> {
    top_por(
        reproducciones,
        n,
        |r| r.artista().to_string(),
        |r| if es_escucha(r) { 1 } else { 0 },
    )
}

fn top_por<K: Ord + std::hash::Hash>(
    reproducciones: &[Reproduccion],
    n: usize,
    clave: impl Fn(&Reproduccion) -> K,
    valor: impl Fn(&Reproduccion) -> u64,
) -> Vec<(K, u64)> {
    let mut conteo = HashMap::new();
    for r in reproducciones {
        *conteo.entry(clave(r)).or_insert(0) += valor(r);
    }
    let mut ranking: Vec<(K, u64)> = conteo.into_iter().collect();
    ranking.retain(|(_, total)| *total > 0);
    ranking.sort_by(|a, b| a.1.cmp(&b.1).reverse().then_with(|| a.0.cmp(&b.0)));
    ranking.truncate(n);
    ranking
}

pub fn top_artistas_por_tiempo(reproducciones: &[Reproduccion], n: usize) -> Vec<(String, u64)> {
    top_por(
        reproducciones,
        n,
        |r| r.artista().to_string(),
        |r| r.ms_reproducidos().unwrap_or(0),
    )
}

pub fn top_canciones_por_tiempo(
    reproducciones: &[Reproduccion],
    n: usize,
) -> Vec<((String, String), u64)> {
    top_por(
        reproducciones,
        n,
        |r| (r.artista().to_string(), r.cancion().to_string()),
        |r| r.ms_reproducidos().unwrap_or(0),
    )
}

pub fn top_albumes(reproducciones: &[Reproduccion], n: usize) -> Vec<((String, String), u64)> {
    let con_album = filtrar(reproducciones, |r| r.album().is_some());
    top_por(
        &con_album,
        n,
        |r| (r.artista().to_string(), r.album().unwrap().to_string()),
        |r| if es_escucha(r) { 1 } else { 0 },
    )
}

pub fn minutos_por_anio(reproducciones: &[Reproduccion]) -> Vec<(i32, u64)> {
    let mut totales = BTreeMap::new();
    for r in reproducciones {
        *totales.entry(r.fecha().year()).or_insert(0) += r.ms_reproducidos().unwrap_or(0);
    }
    totales
        .into_iter()
        .map(|(anio, ms)| (anio, ms / 60_000))
        .collect()
}

pub fn top_albumes_por_tiempo(
    reproducciones: &[Reproduccion],
    n: usize,
) -> Vec<((String, String), u64)> {
    let con_album = filtrar(reproducciones, |r| r.album().is_some());
    top_por(
        &con_album,
        n,
        |r| (r.artista().to_string(), r.album().unwrap().to_string()),
        |r| r.ms_reproducidos().unwrap_or(0),
    )
}

pub fn top_canciones(reproducciones: &[Reproduccion], n: usize) -> Vec<((String, String), u64)> {
    top_por(
        reproducciones,
        n,
        |r| (r.artista().to_string(), r.cancion().to_string()),
        |r| if es_escucha(r) { 1 } else { 0 },
    )
}

pub fn filtrar(
    reproducciones: &[Reproduccion],
    condicion: impl Fn(&Reproduccion) -> bool,
) -> Vec<Reproduccion> {
    reproducciones
        .iter()
        .filter(|r| condicion(r))
        .cloned()
        .collect()
}

pub fn total_minutos(reproducciones: &[Reproduccion]) -> u64 {
    reproducciones
        .iter()
        .filter_map(|r| r.ms_reproducidos())
        .sum::<u64>()
        / 60_000
}

pub fn ultimas(reproducciones: &[Reproduccion], n: usize) -> Vec<Reproduccion> {
    let mut ordenadas = reproducciones.to_vec();
    ordenadas.sort_by_key(|r| r.fecha());
    ordenadas.reverse();
    ordenadas.truncate(n);
    ordenadas
}

pub fn minutos_por_dia(
    reproducciones: &[Reproduccion],
    zona: FixedOffset,
) -> Vec<(NaiveDate, u64)> {
    let mut totales = BTreeMap::new();
    for r in reproducciones {
        *totales
            .entry(r.fecha().with_timezone(&zona).date_naive())
            .or_insert(0) += r.ms_reproducidos().unwrap_or(0);
    }
    totales
        .into_iter()
        .map(|(dia, ms)| (dia, ms / 60_000))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dominio::contexto::Servicio;
    use chrono::DateTime;

    fn escucha(artista: &str) -> Reproduccion {
        Reproduccion::new(
            Servicio::Spotify,
            DateTime::default(),
            "Tema".to_string(),
            artista.to_string(),
        )
        .con_ms(Some(MINIMO_MS))
    }

    #[test]
    fn ordena_por_cantidad_y_desempata_por_nombre() {
        let datos = [
            escucha("Zeta"),
            escucha("Beta"),
            escucha("Alfa"),
            escucha("Beta"),
            escucha("Zeta"),
            escucha("Zeta"),
            escucha("Gama"),
            escucha("Gama"),
        ];

        let esperado = vec![
            ("Zeta".to_string(), 3),
            ("Beta".to_string(), 2),
            ("Gama".to_string(), 2),
        ];

        assert_eq!(top_artistas(&datos, 3), esperado);
    }

    #[test]
    fn ordena_por_tiempo_escuchado() {
        let repro = |artista: &str, ms| {
            Reproduccion::new(
                Servicio::Spotify,
                chrono::Utc::now(),
                "tema".to_string(),
                artista.to_string(),
            )
            .con_ms(Some(ms))
        };
        let historial = [
            repro("Charly", 3000),
            repro("Soda Stereo", 200000),
            repro("Charly", 4000),
            repro("Charly", 2000),
        ];

        let top = top_artistas_por_tiempo(&historial, 2);

        assert_eq!(
            top,
            vec![
                ("Soda Stereo".to_string(), 200000),
                ("Charly".to_string(), 9000)
            ]
        );
    }
    #[test]
    fn separa_canciones_homonimas_de_distintos_artistas() {
        let tema = |artista: &str, cancion: &str| {
            Reproduccion::new(
                Servicio::Spotify,
                DateTime::default(),
                cancion.to_string(),
                artista.to_string(),
            )
            .con_ms(Some(MINIMO_MS))
        };
        let historial = [tema("A", "Intro"), tema("B", "Intro"), tema("B", "Intro")];

        assert_eq!(
            top_canciones(&historial, 5),
            vec![
                (("B".to_string(), "Intro".to_string()), 2),
                (("A".to_string(), "Intro".to_string()), 1),
            ]
        );
    }
    #[test]
    fn ordena_canciones_por_tiempo_y_no_por_cantidad() {
        let tema = |artista: &str, ms| {
            Reproduccion::new(
                Servicio::Spotify,
                DateTime::default(),
                "Intro".to_string(),
                artista.to_string(),
            )
            .con_ms(Some(ms))
        };
        let historial = [tema("A", 1000), tema("A", 1000), tema("B", 5000)];

        assert_eq!(
            top_canciones_por_tiempo(&historial, 5),
            vec![
                (("B".to_string(), "Intro".to_string()), 5000),
                (("A".to_string(), "Intro".to_string()), 2000),
            ]
        );
    }
    #[test]
    fn albumes_ignora_las_sin_album_y_separa_por_artista() {
        let tema = |artista: &str, album: Option<&str>, ms| {
            Reproduccion::new(
                Servicio::Spotify,
                DateTime::default(),
                "Tema".to_string(),
                artista.to_string(),
            )
            .con_album(album.map(str::to_string))
            .con_ms(Some(ms))
        };
        let historial = [
            tema("A", Some("Grandes Exitos"), 40_000),
            tema("A", Some("Grandes Exitos"), 40_000),
            tema("B", Some("Grandes Exitos"), 200_000),
            tema("B", None, 90_000),
        ];
        let de =
            |artista: &str, total| ((artista.to_string(), "Grandes Exitos".to_string()), total);

        assert_eq!(top_albumes(&historial, 5), vec![de("A", 2), de("B", 1)]);
        assert_eq!(
            top_albumes_por_tiempo(&historial, 5),
            vec![de("B", 200_000), de("A", 80_000)]
        );
    }
    #[test]
    fn minutos_por_anio_suma_antes_de_redondear_y_ordena_por_anio() {
        let tema = |fecha: &str, ms| {
            Reproduccion::new(
                Servicio::Spotify,
                fecha.parse().unwrap(),
                "Tema".to_string(),
                "A".to_string(),
            )
            .con_ms(ms)
        };
        let historial = [
            tema("2025-03-01T00:00:00Z", Some(90_000)),
            tema("2024-03-01T00:00:00Z", Some(60_000)),
            tema("2025-04-01T00:00:00Z", Some(90_000)),
            tema("2025-05-01T00:00:00Z", None),
        ];

        assert_eq!(minutos_por_anio(&historial), vec![(2024, 1), (2025, 3)]);
    }
    #[test]
    fn del_anio_deja_solo_las_de_ese_anio() {
        let tema = |fecha: &str| {
            Reproduccion::new(
                Servicio::Spotify,
                fecha.parse().unwrap(),
                "Tema".to_string(),
                "A".to_string(),
            )
            .con_ms(Some(1000))
        };
        let historial = [
            tema("2024-12-31T23:59:59Z"),
            tema("2025-01-01T00:00:00Z"),
            tema("2025-06-15T12:00:00Z"),
            tema("2026-01-01T00:00:00Z"),
        ];

        assert_eq!(del_anio(&historial, 2025), historial[1..3]);
    }

    #[test]
    fn es_escucha_desde_los_30_segundos_o_sin_duracion() {
        let con = |ms| escucha("A").con_ms(ms);

        assert!(!es_escucha(&con(Some(0))));
        assert!(!es_escucha(&con(Some(29_999))));
        assert!(es_escucha(&con(Some(30_000))));
        assert!(es_escucha(&con(None)));
    }

    #[test]
    fn las_cortas_no_suman_cantidad_pero_si_tiempo() {
        let historial = [
            escucha("A").con_ms(Some(1000)),
            escucha("A").con_ms(Some(40_000)),
            escucha("B").con_ms(Some(1000)),
        ];

        assert_eq!(top_artistas(&historial, 5), vec![("A".to_string(), 1)]);
        assert_eq!(
            top_artistas_por_tiempo(&historial, 5),
            vec![("A".to_string(), 41_000), ("B".to_string(), 1000)]
        );
    }

    #[test]
    fn minutos_por_dia_usa_la_zona_horaria() {
        let tema = |fecha: &str| {
            Reproduccion::new(
                Servicio::Spotify,
                fecha.parse().unwrap(),
                "Tema".to_string(),
                "A".to_string(),
            )
            .con_ms(Some(60_000))
        };
        let argentina = FixedOffset::west_opt(3 * 3600).unwrap();
        let historial = [tema("2026-12-29T01:00:00Z"), tema("2026-12-29T12:00:00Z")];
        let dia = |d| NaiveDate::from_ymd_opt(2026, 12, d).unwrap();

        assert_eq!(
            minutos_por_dia(&historial, argentina),
            vec![(dia(28), 1), (dia(29), 1)]
        );
    }

    #[test]
    fn ultimas_devuelve_las_mas_nuevas_primero() {
        let tema = |segundos, nombre: &str| {
            Reproduccion::new(
                Servicio::Spotify,
                DateTime::from_timestamp(segundos, 0).unwrap(),
                nombre.to_string(),
                "A".to_string(),
            )
        };
        let historial = [tema(2, "B"), tema(3, "C"), tema(1, "A")];

        assert_eq!(ultimas(&historial, 2), [tema(3, "C"), tema(2, "B")]);
        assert_eq!(ultimas(&historial, 10).len(), 3);
    }
}
