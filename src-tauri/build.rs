fn main() {
    // Las credenciales de MusicBrainz se leen de un archivo que no está en el repositorio.
    println!("cargo:rerun-if-changed=oauth.env");
    if let Ok(texto) = std::fs::read_to_string("oauth.env") {
        for (clave, valor) in texto.lines().filter_map(|l| l.split_once('=')) {
            let (clave, valor) = (clave.trim(), valor.trim());
            if clave.starts_with("MB_") && !valor.is_empty() {
                println!("cargo:rustc-env={clave}={valor}");
            }
        }
    }
    tauri_build::build()
}
