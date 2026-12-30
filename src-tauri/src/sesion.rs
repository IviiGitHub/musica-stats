//! Inicio de sesión con la cuenta de MusicBrainz, que es la que usa ListenBrainz.
//! El token solo sirve para saber el nombre de usuario y no se guarda.
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::path::Path;
use std::time::Duration;

const CLIENTE: Option<&str> = option_env!("MB_CLIENT_ID");
const SECRETO: Option<&str> = option_env!("MB_CLIENT_SECRET");
const VUELTA: &str = "local.musicastats.app://auth";

// Se guardan en archivos porque Android puede cerrar la app mientras está el navegador.
const PENDIENTE: &str = "inicio_pendiente";
const CUENTA: &str = "cuenta";

#[derive(Deserialize)]
struct Token {
    access_token: String,
}

#[derive(Deserialize)]
struct Perfil {
    sub: String,
}

fn credenciales() -> Result<(&'static str, &'static str), String> {
    CLIENTE
        .zip(SECRETO)
        .ok_or_else(|| "La app se compiló sin las credenciales de MusicBrainz".to_string())
}

fn aleatorio() -> Result<String, String> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(|e| e.to_string())?;
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}

fn desafio(verificador: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verificador.as_bytes()))
}

/// Los valores que esperamos (códigos y estados) no necesitan decodificarse.
fn parametro<'a>(enlace: &'a str, nombre: &str) -> Option<&'a str> {
    let consulta = enlace.strip_prefix(VUELTA)?.split_once('?')?.1;
    consulta
        .split('&')
        .filter_map(|par| par.split_once('='))
        .find(|(clave, _)| *clave == nombre)
        .map(|(_, valor)| valor.split('#').next().unwrap_or(valor))
}

pub fn cuenta(carpeta: &Path) -> Option<String> {
    std::fs::read_to_string(carpeta.join(CUENTA)).ok()
}

pub fn cerrar(carpeta: &Path) -> Result<(), String> {
    match std::fs::remove_file(carpeta.join(CUENTA)) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
        _ => Ok(()),
    }
}

/// Devuelve la página que hay que abrir en el navegador.
pub fn empezar(carpeta: &Path) -> Result<String, String> {
    let (cliente, _) = credenciales()?;
    let estado = aleatorio()?;
    let verificador = aleatorio()?;
    std::fs::write(carpeta.join(PENDIENTE), format!("{estado}\n{verificador}"))
        .map_err(|e| e.to_string())?;
    Ok(format!(
        "https://musicbrainz.org/oauth2/authorize?response_type=code&client_id={cliente}\
         &redirect_uri=local.musicastats.app%3A%2F%2Fauth&scope=profile&state={estado}\
         &code_challenge={}&code_challenge_method=S256",
        desafio(&verificador)
    ))
}

/// Recibe el enlace con el que vuelve el navegador. `None` si no había un inicio en curso.
pub fn terminar(carpeta: &Path, enlace: &str) -> Result<Option<String>, String> {
    let Ok(pendiente) = std::fs::read_to_string(carpeta.join(PENDIENTE)) else {
        return Ok(None);
    };
    let Some((estado, verificador)) = pendiente.split_once('\n') else {
        return Ok(None);
    };
    // Sin el estado que generamos, el enlace no viene de este inicio de sesión.
    if parametro(enlace, "state") != Some(estado) {
        return Ok(None);
    }
    std::fs::remove_file(carpeta.join(PENDIENTE)).map_err(|e| e.to_string())?;
    let Some(codigo) = parametro(enlace, "code") else {
        return Err("No se autorizó el inicio de sesión".to_string());
    };

    let (cliente, secreto) = credenciales()?;
    let agente: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(20)))
        .user_agent(concat!(
            "musica-stats/",
            env!("CARGO_PKG_VERSION"),
            " ( https://github.com/IviiGitHub/musica-stats )"
        ))
        .build()
        .into();
    let fallo = |e: ureq::Error| format!("No se pudo iniciar sesión: {e}");
    let texto = agente
        .post("https://musicbrainz.org/oauth2/token")
        .send_form([
            ("grant_type", "authorization_code"),
            ("code", codigo),
            ("client_id", cliente),
            ("client_secret", secreto),
            ("redirect_uri", VUELTA),
            ("code_verifier", verificador),
        ])
        .map_err(fallo)?
        .body_mut()
        .read_to_string()
        .map_err(fallo)?;
    let token: Token =
        serde_json::from_str(&texto).map_err(|_| "Respuesta inesperada al pedir el token")?;
    let texto = agente
        .get("https://musicbrainz.org/oauth2/userinfo")
        .header("Authorization", format!("Bearer {}", token.access_token))
        .call()
        .map_err(fallo)?
        .body_mut()
        .read_to_string()
        .map_err(fallo)?;
    let perfil: Perfil =
        serde_json::from_str(&texto).map_err(|_| "Respuesta inesperada al pedir el usuario")?;

    std::fs::write(carpeta.join(CUENTA), &perfil.sub).map_err(|e| e.to_string())?;
    Ok(Some(perfil.sub))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desafio_pkce_del_ejemplo_del_estandar() {
        // RFC 7636, apéndice B.
        assert_eq!(
            desafio("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"),
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
    }

    #[test]
    fn lee_los_parametros_del_enlace_de_vuelta() {
        let enlace = "local.musicastats.app://auth?code=abc&state=xyz#_";
        assert_eq!(parametro(enlace, "code"), Some("abc"));
        assert_eq!(parametro(enlace, "state"), Some("xyz"));
        assert_eq!(parametro("otra://auth?code=abc", "code"), None);
    }

    #[test]
    fn ignora_enlaces_que_no_son_del_inicio_en_curso() {
        let carpeta = std::env::temp_dir().join("musica_stats_sesion");
        std::fs::create_dir_all(&carpeta).unwrap();
        std::fs::write(carpeta.join(PENDIENTE), "esperado\nverificador").unwrap();

        let ajeno = "local.musicastats.app://auth?code=abc&state=otro";

        assert_eq!(terminar(&carpeta, ajeno), Ok(None));
        assert_eq!(cuenta(&carpeta), None);
    }
}
