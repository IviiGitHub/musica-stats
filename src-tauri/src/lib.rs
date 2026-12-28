use chrono::Datelike;
use musica_stats::dominio::contexto::Plataforma;
use musica_stats::dominio::reproduccion::Reproduccion;
use musica_stats::filtro::Filtro;
use musica_stats::importadores::spotify::importar_carpeta;
use musica_stats::ranking::{
    filtrar, top_artistas, top_artistas_por_tiempo, top_canciones, total_minutos,
};
use musica_stats::repositorio::{Repositorio, sqlite::RepositorioSqlite};
use serde::Serialize;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tauri::Manager;

struct Carpeta(PathBuf);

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
    minutos_totales: u64,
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

fn abrir(carpeta: &Path) -> Result<RepositorioSqlite, String> {
    std::fs::create_dir_all(carpeta).map_err(|e| e.to_string())?;
    let base = carpeta.join("musica.db");
    RepositorioSqlite::abrir(&base.to_string_lossy())
        .map_err(|e| format!("No se pudo abrir la base: {e:?}"))
}

#[tauri::command(async)]
fn resumen(
    anio: Option<i32>,
    plataforma: Option<String>,
    salteadas: bool,
    puestos: usize,
    estado: tauri::State<Historial>,
    carpeta: tauri::State<Carpeta>,
) -> Result<Resumen, String> {
    let mut guardado = estado.0.lock().map_err(|e| e.to_string())?;
    if guardado.is_none() {
        let cargado = abrir(&carpeta.0)?
            .cargar()
            .map_err(|e| format!("No se pudo cargar: {e:?}"))?;
        *guardado = Some(cargado);
    }
    let todo = guardado.as_deref().unwrap_or_default();

    let anios: BTreeSet<i32> = todo.iter().map(|r| r.fecha().year()).collect();
    let filtro = Filtro {
        anio,
        plataforma: plataforma.as_deref().map(Plataforma::desde_texto),
        solo_salteadas: salteadas,
    };
    let filtrado = filtrar(todo, |r| filtro.coincide(r));
    let elegidas = &filtrado[..];

    Ok(Resumen {
        total: elegidas.len(),
        minutos_totales: total_minutos(elegidas),
        anios: anios.into_iter().rev().collect(),
        artistas: top_artistas(elegidas, puestos)
            .into_iter()
            .map(|(a, v)| puesto(a, None, v))
            .collect(),
        minutos: top_artistas_por_tiempo(elegidas, puestos)
            .into_iter()
            .map(|(a, ms)| puesto(a, None, ms / 60_000))
            .collect(),
        canciones: top_canciones(elegidas, puestos)
            .into_iter()
            .map(|((a, c), v)| puesto(c, Some(a), v))
            .collect(),
    })
}

#[tauri::command(async)]
fn importar(estado: tauri::State<Historial>, carpeta: tauri::State<Carpeta>) -> Result<(), String> {
    let nuevas = importar_carpeta(&carpeta.0).map_err(|e| format!("No se pudo importar: {e:?}"))?;
    abrir(&carpeta.0)?
        .guardar(nuevas)
        .map_err(|e| format!("No se pudo guardar: {e:?}"))?;
    *estado.0.lock().map_err(|e| e.to_string())? = None;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(Historial::default())
        .setup(|app| {
            let carpeta = if cfg!(target_os = "android") {
                app.path().app_data_dir()?.join("datos")
            } else {
                PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../datos"))
            };
            std::fs::create_dir_all(&carpeta)?;
            app.manage(Carpeta(carpeta));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![resumen, importar])
        .run(tauri::generate_context!())
        .expect("no se pudo iniciar la aplicación");
}
