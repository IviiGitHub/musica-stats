//! Descarga las escuchas públicas de un usuario de ListenBrainz.
use musica_stats::dominio::reproduccion::Reproduccion;
use musica_stats::importadores::listenbrainz;
use std::time::Duration;

const POR_PAGINA: usize = 100;
// Tope por sincronización: la documentación pide no recorrer historiales enteros así.
const MAXIMO_PAGINAS: usize = 20;

// Los nombres de usuario pueden tener espacios y otros signos.
fn codificar(texto: &str) -> String {
    texto
        .bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'~' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// Trae las escuchas posteriores a `desde` (segundos UTC). Sin `desde`, solo las últimas.
pub fn descargar(usuario: &str, desde: Option<i64>) -> Result<Vec<Reproduccion>, String> {
    let agente: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(20)))
        .user_agent(concat!(
            "musica-stats/",
            env!("CARGO_PKG_VERSION"),
            " ( https://github.com/IviiGitHub/musica-stats )"
        ))
        .build()
        .into();
    let base = format!(
        "https://api.listenbrainz.org/1/user/{}/listens?count={POR_PAGINA}",
        codificar(usuario)
    );

    let mut todas: Vec<Reproduccion> = Vec::new();
    let mut antes_de: Option<i64> = None;
    for _ in 0..MAXIMO_PAGINAS {
        let url = match antes_de {
            Some(ts) => format!("{base}&max_ts={ts}"),
            None => base.clone(),
        };
        let texto = agente
            .get(&url)
            .call()
            .map_err(|e| match e {
                ureq::Error::StatusCode(404) => {
                    format!("No existe el usuario \"{usuario}\" en ListenBrainz")
                }
                otro => format!("No se pudo consultar ListenBrainz: {otro}"),
            })?
            .body_mut()
            .read_to_string()
            .map_err(|e| format!("No se pudo leer la respuesta: {e}"))?;
        // A veces, en vez de los datos llega una página que pide verificar el navegador.
        if texto.trim_start().starts_with('<') {
            return Err(
                "ListenBrainz frenó la consulta con un control contra bots. Probá más tarde."
                    .to_string(),
            );
        }
        let pagina = listenbrainz::importar(&texto)
            .map_err(|e| format!("ListenBrainz respondió algo inesperado: {e}"))?;

        let completa = pagina.len() == POR_PAGINA;
        antes_de = pagina.iter().map(|r| r.fecha().timestamp()).min();
        todas.extend(pagina);

        // Se sigue hacia atrás solo hasta alcanzar lo que ya se había traído.
        let alcanzado = match (desde, antes_de) {
            (Some(desde), Some(mas_vieja)) => mas_vieja <= desde,
            _ => true,
        };
        if !completa || alcanzado {
            break;
        }
        std::thread::sleep(Duration::from_secs(1));
    }
    Ok(todas)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codifica_los_nombres_para_la_direccion() {
        assert_eq!(codificar("Crimson_5"), "Crimson_5");
        assert_eq!(codificar("a b/ñ?"), "a%20b%2F%C3%B1%3F");
    }

    // Necesita red: cargo test -p musica-stats-ui -- --ignored
    #[test]
    #[ignore]
    fn descarga_de_verdad() {
        let usuario = std::env::var("USUARIO_LB").unwrap();
        let escuchas = descargar(&usuario, None).unwrap();
        println!("descargadas: {}", escuchas.len());
        assert!(!escuchas.is_empty());
    }
}
