use crate::dominio::reproduccion::Reproduccion;
use std::collections::HashMap;

pub fn top_artistas(reproducciones: &[Reproduccion], n: usize) -> Vec<(String, u32)> {
    let mut conteo = HashMap::new();
    for r in reproducciones {
        *conteo.entry(r.artista().to_string()).or_insert(0) += 1;
    }
    let mut ranking: Vec<(String, u32)> = conteo.into_iter().collect();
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
}
