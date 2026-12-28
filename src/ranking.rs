use crate::dominio::reproduccion::Reproduccion;
use std::collections::HashMap;

pub fn top_artistas(reproducciones: &[Reproduccion], n: usize) -> Vec<(String, u64)> {
    top_por(reproducciones, n, |_| 1)
}

fn top_por(
    reproducciones: &[Reproduccion],
    n: usize,
    valor: impl Fn(&Reproduccion) -> u64,
) -> Vec<(String, u64)> {
    let mut conteo = HashMap::new();
    for r in reproducciones {
        *conteo.entry(r.artista().to_string()).or_insert(0) += valor(r);
    }
    let mut ranking: Vec<(String, u64)> = conteo.into_iter().collect();
    ranking.sort_by(|a, b| a.1.cmp(&b.1).reverse().then_with(|| a.0.cmp(&b.0)));
    ranking.truncate(n);
    ranking
}

pub fn top_artistas_por_tiempo(reproducciones: &[Reproduccion], n: usize) -> Vec<(String, u64)> {
    top_por(reproducciones, n, |r| r.ms_reproducidos())
}

pub fn top_canciones(
    reproducciones: &[Reproduccion],
    n: usize,
) -> Vec<((String, String), u64)> {
    let mut conteo = HashMap::new();
    for r in reproducciones {
        *conteo.entry((r.artista().to_string(),r.cancion().to_string())).or_insert(0) += 1;
    }
    let mut ranking: Vec<((String, String),u64)> = conteo.into_iter().collect();
    ranking.sort_by(|a, b| a.1.cmp(&b.1).reverse().then_with(|| a.0.cmp(&b.0)));
    ranking.truncate(n);
    ranking
}


#[cfg(test)]
mod tests {
    use super::*;
    use chrono::DateTime;

    fn escucha(artista: &str) -> Reproduccion {
        Reproduccion::new(
            DateTime::default(),
            1000,
            "Tema".to_string(),
            artista.to_string(),
        )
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
                chrono::Utc::now(),
                ms,
                "tema".to_string(),
                artista.to_string(),
            )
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
        Reproduccion::new(DateTime::default(), 1000, cancion.to_string(), artista.to_string())
    };
    let historial = [
        tema("A", "Intro"),
        tema("B", "Intro"),
        tema("B", "Intro"),
    ];

    assert_eq!(
        top_canciones(&historial, 5),
        vec![
            (("B".to_string(), "Intro".to_string()), 2),
            (("A".to_string(), "Intro".to_string()), 1),
        ]
    );
}
}
