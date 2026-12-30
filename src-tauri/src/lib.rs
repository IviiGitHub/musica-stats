mod listenbrainz;
mod sesion;

use chrono::{DateTime, Datelike, FixedOffset};
use musica_stats::dominio::contexto::Plataforma;
use musica_stats::dominio::reproduccion::Reproduccion;
use musica_stats::filtro::Filtro;
use musica_stats::importadores::spotify;
use musica_stats::ranking::{
    es_escucha, filtrar, minutos_por_anio, minutos_por_dia, top_albumes, top_albumes_por_tiempo,
    top_artistas, top_artistas_por_tiempo, top_canciones, top_canciones_por_tiempo, total_minutos,
    ultimas,
};
use musica_stats::repositorio::{Repositorio, sqlite::RepositorioSqlite};
use serde::Serialize;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use tauri::{Emitter, Manager};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_fs::FsExt;
use tauri_plugin_opener::OpenerExt;

struct Carpeta(PathBuf);

#[derive(Default)]
struct Historial(Mutex<Option<Vec<Reproduccion>>>);

#[derive(Clone, Serialize)]
struct Progreso {
    hechos: usize,
    total: usize,
}

#[derive(Serialize)]
struct Puesto {
    nombre: String,
    detalle: Option<String>,
    valor: u64,
}

#[derive(Serialize)]
struct Anual {
    anio: i32,
    valor: u64,
}

#[derive(Serialize)]
struct Escucha {
    fecha: i64,
    cancion: String,
    artista: String,
}

#[derive(Serialize)]
struct Diario {
    dia: String,
    valor: u64,
}

#[derive(Serialize)]
struct Resumen {
    total: usize,
    reproducciones: usize,
    minutos_totales: u64,
    anios: Vec<i32>,
    ultima: Option<i64>,
    por_anio: Vec<Anual>,
    por_dia: Vec<Diario>,
    artistas: Vec<Puesto>,
    minutos: Vec<Puesto>,
    canciones: Vec<Puesto>,
    canciones_tiempo: Vec<Puesto>,
    albumes: Vec<Puesto>,
    albumes_tiempo: Vec<Puesto>,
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

fn historial<'a>(
    estado: &'a Historial,
    carpeta: &Path,
) -> Result<MutexGuard<'a, Option<Vec<Reproduccion>>>, String> {
    let mut guardado = estado.0.lock().map_err(|e| e.to_string())?;
    if guardado.is_none() {
        let cargado = abrir(carpeta)?
            .cargar()
            .map_err(|e| format!("No se pudo cargar: {e:?}"))?;
        *guardado = Some(cargado);
    }
    Ok(guardado)
}

#[tauri::command(async)]
fn escuchas(
    desde: i64,
    hasta: i64,
    estado: tauri::State<Historial>,
    carpeta: tauri::State<Carpeta>,
) -> Result<Vec<Escucha>, String> {
    let guardado = historial(&estado, &carpeta.0)?;
    let filtro = Filtro {
        desde: DateTime::from_timestamp_millis(desde),
        hasta: DateTime::from_timestamp_millis(hasta),
        ..Filtro::default()
    };
    let mut lista: Vec<Escucha> = guardado
        .as_deref()
        .unwrap_or_default()
        .iter()
        .filter(|r| filtro.coincide(r))
        .map(|r| Escucha {
            fecha: r.fecha().timestamp_millis(),
            cancion: r.cancion().to_string(),
            artista: r.artista().to_string(),
        })
        .collect();
    lista.sort_by_key(|e| e.fecha);
    Ok(lista)
}

#[tauri::command(async)]
fn ultimas_escuchas(
    n: usize,
    estado: tauri::State<Historial>,
    carpeta: tauri::State<Carpeta>,
) -> Result<Vec<Escucha>, String> {
    let guardado = historial(&estado, &carpeta.0)?;
    Ok(ultimas(guardado.as_deref().unwrap_or_default(), n)
        .iter()
        .map(|r| Escucha {
            fecha: r.fecha().timestamp_millis(),
            cancion: r.cancion().to_string(),
            artista: r.artista().to_string(),
        })
        .collect())
}

// Los argumentos son los campos que manda la pantalla más los dos estados que inyecta Tauri.
#[allow(clippy::too_many_arguments)]
#[tauri::command(async)]
fn resumen(
    anio: Option<i32>,
    plataforma: Option<String>,
    salteadas: bool,
    desde: Option<i64>,
    hasta: Option<i64>,
    // Minutos que la hora del teléfono está adelantada respecto de UTC.
    desfase: Option<i32>,
    puestos: usize,
    estado: tauri::State<Historial>,
    carpeta: tauri::State<Carpeta>,
) -> Result<Resumen, String> {
    let guardado = historial(&estado, &carpeta.0)?;
    let todo = guardado.as_deref().unwrap_or_default();

    let anios: BTreeSet<i32> = todo.iter().map(|r| r.fecha().year()).collect();
    let filtro = Filtro {
        anio,
        plataforma: plataforma.as_deref().map(Plataforma::desde_texto),
        solo_salteadas: salteadas,
        desde: desde.and_then(DateTime::from_timestamp_millis),
        hasta: hasta.and_then(DateTime::from_timestamp_millis),
    };
    let filtrado = filtrar(todo, |r| filtro.coincide(r));
    let elegidas = &filtrado[..];
    let zona = FixedOffset::east_opt(desfase.unwrap_or(0) * 60).ok_or("Zona horaria inválida")?;

    Ok(Resumen {
        total: elegidas.len(),
        reproducciones: elegidas.iter().filter(|r| es_escucha(r)).count(),
        minutos_totales: total_minutos(elegidas),
        anios: anios.into_iter().rev().collect(),
        ultima: todo.iter().map(|r| r.fecha().timestamp_millis()).max(),
        por_anio: minutos_por_anio(elegidas)
            .into_iter()
            .map(|(anio, valor)| Anual { anio, valor })
            .collect(),
        por_dia: minutos_por_dia(elegidas, zona)
            .into_iter()
            .map(|(dia, valor)| Diario {
                dia: dia.to_string(),
                valor,
            })
            .collect(),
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
        canciones_tiempo: top_canciones_por_tiempo(elegidas, puestos)
            .into_iter()
            .map(|((a, c), ms)| puesto(c, Some(a), ms / 60_000))
            .collect(),
        albumes: top_albumes(elegidas, puestos)
            .into_iter()
            .map(|((artista, album), v)| puesto(album, Some(artista), v))
            .collect(),
        albumes_tiempo: top_albumes_por_tiempo(elegidas, puestos)
            .into_iter()
            .map(|((artista, album), ms)| puesto(album, Some(artista), ms / 60_000))
            .collect(),
    })
}

// Devuelve cuántos archivos se importaron; 0 si se cerró el selector.
// El diálogo bloquea, por eso el comando es async: no puede correr en el hilo de la pantalla.
#[tauri::command(async)]
fn importar(
    app: tauri::AppHandle,
    estado: tauri::State<Historial>,
    carpeta: tauri::State<Carpeta>,
) -> Result<usize, String> {
    let Some(archivos) = app.dialog().file().blocking_pick_files() else {
        return Ok(0);
    };
    let cantidad = archivos.len();
    let mut repo = abrir(&carpeta.0)?;

    // De a un archivo, para no tener todo el historial dos veces en memoria.
    for (i, archivo) in archivos.into_iter().enumerate() {
        let numero = i + 1;
        app.emit(
            "progreso",
            Progreso {
                hechos: i,
                total: cantidad,
            },
        )
        .map_err(|e| e.to_string())?;
        let texto = app
            .fs()
            .read_to_string(archivo)
            .map_err(|e| format!("No se pudo leer el archivo {numero}: {e}"))?;
        let nuevas = spotify::importar(&texto).map_err(|e| {
            format!("El archivo {numero} no es un historial de Spotify en JSON: {e}")
        })?;
        repo.guardar(nuevas)
            .map_err(|e| format!("No se pudo guardar: {e:?}"))?;
        *estado.0.lock().map_err(|e| e.to_string())? = None;
    }
    Ok(cantidad)
}

#[derive(Serialize)]
struct Sincronizacion {
    nuevas: usize,
    // Segundos UTC de la escucha más reciente recibida: la próxima vez se pide desde ahí.
    ultima: Option<i64>,
}

#[tauri::command(async)]
fn sincronizar(
    desde: Option<i64>,
    estado: tauri::State<Historial>,
    carpeta: tauri::State<Carpeta>,
) -> Result<Sincronizacion, String> {
    let usuario = sesion::cuenta(&carpeta.0).ok_or("Primero iniciá sesión")?;
    let recibidas = listenbrainz::descargar(&usuario, desde)?;
    let ultima = recibidas.iter().map(|r| r.fecha().timestamp()).max();

    let antes = historial(&estado, &carpeta.0)?.as_ref().map_or(0, Vec::len);
    abrir(&carpeta.0)?
        .guardar(recibidas)
        .map_err(|e| format!("No se pudo guardar: {e:?}"))?;
    *estado.0.lock().map_err(|e| e.to_string())? = None;
    let despues = historial(&estado, &carpeta.0)?.as_ref().map_or(0, Vec::len);

    Ok(Sincronizacion {
        nuevas: despues - antes,
        ultima: ultima.or(desde),
    })
}

#[tauri::command]
fn cuenta(carpeta: tauri::State<Carpeta>) -> Option<String> {
    sesion::cuenta(&carpeta.0)
}

#[tauri::command(async)]
fn iniciar_sesion(app: tauri::AppHandle, carpeta: tauri::State<Carpeta>) -> Result<(), String> {
    let direccion = sesion::empezar(&carpeta.0)?;
    app.opener()
        .open_url(direccion, None::<&str>)
        .map_err(|e| format!("No se pudo abrir el navegador: {e}"))
}

#[tauri::command(async)]
fn terminar_sesion(
    enlace: String,
    carpeta: tauri::State<Carpeta>,
) -> Result<Option<String>, String> {
    sesion::terminar(&carpeta.0, &enlace)
}

#[tauri::command]
fn cerrar_sesion(carpeta: tauri::State<Carpeta>) -> Result<(), String> {
    sesion::cerrar(&carpeta.0)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_deep_link::init())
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
        .invoke_handler(tauri::generate_handler![
            resumen,
            escuchas,
            ultimas_escuchas,
            importar,
            sincronizar,
            cuenta,
            iniciar_sesion,
            terminar_sesion,
            cerrar_sesion
        ])
        .run(tauri::generate_context!())
        .expect("no se pudo iniciar la aplicación");
}
