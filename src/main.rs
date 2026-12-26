use musica_stats::importadores::spotify::importar_carpeta;
use musica_stats::ranking::{top_artistas, top_artistas_por_tiempo};
use std::path::Path;

fn main() {
    let ruta = Path::new("datos");

    let reproducciones = match importar_carpeta(ruta) {
        Ok(r) => r,
        Err(e) => {
            println!("No se pudo importar: {:?}", e);
            return;
        }
    };

    println!("Top 5 por cantidad:");
    for (artista, veces) in top_artistas(&reproducciones, 5) {
        println!("  {}: {} reproducciones", artista, veces);
    }

    println!("Top 5 por tiempo:");
    for (artista, ms_totales) in top_artistas_por_tiempo(&reproducciones, 5) {
        println!("  {}: {} minutos", artista, ms_totales / 60_000);
    }
}
