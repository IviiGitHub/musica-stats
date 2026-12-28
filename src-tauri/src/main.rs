// Puente entre la interfaz y la librería: acá no va lógica, solo se la llama.

use chrono::Datelike;
use musica_stats::dominio::reproduccion::Reproduccion;
use musica_stats::importadores::spotify::importar_carpeta;
use musica_stats::ranking::{del_anio, top_artistas, top_artistas_por_tiempo, top_canciones};
use musica_stats::repositorio::{Repositorio, sqlite::RepositorioSqlite};
use serde::Serialize;
use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Mutex;

// Rutas de desarrollo. En el teléfono habrá que usar la carpeta de datos de la app.
const DATOS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../datos");
const BASE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../datos/musica.db");
const PUESTOS: usize = 10;

// El historial se lee una vez de la base y queda en memoria.
#[derive(Default)]
struct Historial(Mutex<Option<Vec<Reproduccion>>>);

#[derive(Serialize)]
struct Puesto {
    nombre: String,
    detalle: Option<String>,
    valor: u64,
}

#[derive(Serialize)]
struct Resumen {
    total: usize,
    anios: Vec<i32>,
    artistas: Vec<Puesto>,
    minutos: Vec<Puesto>,
    canciones: Vec<Puesto>,
}

fn puesto(nombre: String, detalle: Option<String>, valor: u64) -> Puesto {
    Puesto {
        nombre,
        detalle,
        valor,
    }
}

fn abrir() -> Result<RepositorioSqlite, String> {
    std::fs::create_dir_all(DATOS).map_err(|e| e.to_string())?;
    RepositorioSqlite::abrir(BASE).map_err(|e| format!("No se pudo abrir la base: {e:?}"))
}

#[tauri::command(async)]
fn resumen(anio: Option<i32>, estado: tauri::State<Historial>) -> Result<Resumen, String> {
    let mut guardado = estado.0.lock().map_err(|e| e.to_string())?;
    if guardado.is_none() {
        let cargado = abrir()?
            .cargar()
            .map_err(|e| format!("No se pudo cargar: {e:?}"))?;
        *guardado = Some(cargado);
    }
    let todo = guardado.as_deref().unwrap_or_default();

    let anios: BTreeSet<i32> = todo.iter().map(|r| r.fecha().year()).collect();
    let filtrado;
    let elegidas = match anio {
        Some(a) => {
            filtrado = del_anio(todo, a);
            &filtrado[..]
        }
        None => todo,
    };

    Ok(Resumen {
        total: elegidas.len(),
        anios: anios.into_iter().rev().collect(),
        artistas: top_artistas(elegidas, PUESTOS)
            .into_iter()
            .map(|(a, v)| puesto(a, None, v))
            .collect(),
        minutos: top_artistas_por_tiempo(elegidas, PUESTOS)
            .into_iter()
            .map(|(a, ms)| puesto(a, None, ms / 60_000))
            .collect(),
        canciones: top_canciones(elegidas, PUESTOS)
            .into_iter()
            .map(|((a, c), v)| puesto(c, Some(a), v))
            .collect(),
    })
}

#[tauri::command(async)]
fn importar(estado: tauri::State<Historial>) -> Result<(), String> {
    let nuevas =
        importar_carpeta(Path::new(DATOS)).map_err(|e| format!("No se pudo importar: {e:?}"))?;
    abrir()?
        .guardar(nuevas)
        .map_err(|e| format!("No se pudo guardar: {e:?}"))?;
    *estado.0.lock().map_err(|e| e.to_string())? = None;
    Ok(())
}

fn main() {
    tauri::Builder::default()
        .manage(Historial::default())
        .invoke_handler(tauri::generate_handler![resumen, importar])
        .run(tauri::generate_context!())
        .expect("no se pudo iniciar la aplicación");
}
