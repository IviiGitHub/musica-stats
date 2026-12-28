use musica_stats::importadores::spotify::importar_carpeta;
use musica_stats::ranking::{del_anio, top_artistas, top_artistas_por_tiempo, top_canciones};
use musica_stats::repositorio::{Repositorio, sqlite::RepositorioSqlite};
use std::path::Path;

fn main() {
    // abrir la base
    let mut repo = match RepositorioSqlite::abrir("datos/musica.db") {
        Ok(r) => r,
        Err(e) => {
            println!("No se pudo abrir la base: {:?}", e);
            return;
        }
    };

    // importar los JSON solo si se pide: cargo run -- importar
    if std::env::args().any(|a| a == "importar") {
        let reproducciones = match importar_carpeta(Path::new("datos")) {
            Ok(r) => r,
            Err(e) => {
                println!("No se pudo importar: {:?}", e);
                return;
            }
        };
        if let Err(e) = repo.guardar(reproducciones) {
            println!("No se pudo guardar: {:?}", e);
            return;
        }
    }

    let historial = match repo.cargar() {
        Ok(h) => h,
        Err(e) => {
            println!("No se pudo cargar: {:?}", e);
            return;
        }
    };

    println!("Top 5 por cantidad:");
    for (artista, veces) in top_artistas(&historial, 5) {
        println!("  {}: {} reproducciones", artista, veces);
    }

    println!("Top 5 por tiempo:");
    for (artista, ms) in top_artistas_por_tiempo(&historial, 5) {
        println!("  {}: {} minutos", artista, ms / 60_000);
    }

    let anio = 2022;
    let cant = 100;
    let del_2026 = del_anio(&historial, anio);
    println!("Top {} canciones de {}:", cant, anio);
    for ((artista, cancion), veces) in top_canciones(&del_2026, cant) {
        println!(" {} - {}: {}", artista, cancion, veces);
    }
}
