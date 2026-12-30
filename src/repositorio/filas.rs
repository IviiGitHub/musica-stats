use crate::dominio::contexto::{Contexto, Fin, Inicio, Plataforma, Servicio};
use crate::{dominio::reproduccion::Reproduccion, schema::reproducciones};
use chrono::NaiveDateTime;
use diesel::prelude::*;

#[derive(Insertable)]
#[diesel(table_name = reproducciones)]
pub struct NuevaFila {
    pub servicio: String,
    pub fecha: NaiveDateTime,
    pub cancion: String,
    pub artista: String,
    pub album: Option<String>,
    pub ms_reproducidos: Option<i64>,
    pub id_externo: Option<String>,
    pub plataforma: Option<String>,
    pub pais: Option<String>,
    pub inicio: Option<String>,
    pub fin: Option<String>,
    pub aleatorio: Option<bool>,
    pub salteada: Option<bool>,
    pub sin_conexion: Option<bool>,
    pub privada: Option<bool>,
}

impl From<Reproduccion> for NuevaFila {
    fn from(r: Reproduccion) -> Self {
        let c = r.contexto();
        NuevaFila {
            servicio: r.servicio().como_texto().to_string(),
            fecha: r.fecha().naive_utc(),
            cancion: r.cancion().to_string(),
            artista: r.artista().to_string(),
            album: r.album().map(str::to_string),
            ms_reproducidos: r.ms_reproducidos().map(|ms| ms as i64),
            id_externo: c.id_externo.clone(),
            plataforma: c.plataforma.map(|p| p.como_texto().to_string()),
            pais: c.pais.clone(),
            inicio: c.inicio.map(|i| i.como_texto().to_string()),
            fin: c.fin.map(|f| f.como_texto().to_string()),
            aleatorio: c.aleatorio,
            salteada: c.salteada,
            sin_conexion: c.sin_conexion,
            privada: c.privada,
        }
    }
}

#[derive(Queryable, Selectable)]
#[diesel(table_name = reproducciones)]
pub struct Fila {
    pub servicio: String,
    pub fecha: NaiveDateTime,
    pub cancion: String,
    pub artista: String,
    pub album: Option<String>,
    pub ms_reproducidos: Option<i64>,
    pub id_externo: Option<String>,
    pub plataforma: Option<String>,
    pub pais: Option<String>,
    pub inicio: Option<String>,
    pub fin: Option<String>,
    pub aleatorio: Option<bool>,
    pub salteada: Option<bool>,
    pub sin_conexion: Option<bool>,
    pub privada: Option<bool>,
}

impl From<Fila> for Reproduccion {
    fn from(f: Fila) -> Self {
        let contexto = Contexto {
            id_externo: f.id_externo,
            plataforma: f.plataforma.as_deref().map(Plataforma::desde_texto),
            pais: f.pais,
            inicio: f.inicio.as_deref().map(Inicio::desde_texto),
            fin: f.fin.as_deref().map(Fin::desde_texto),
            aleatorio: f.aleatorio,
            salteada: f.salteada,
            sin_conexion: f.sin_conexion,
            privada: f.privada,
        };
        Reproduccion::new(
            Servicio::desde_texto(&f.servicio),
            f.fecha.and_utc(),
            f.cancion,
            f.artista,
        )
        .con_album(f.album)
        .con_ms(f.ms_reproducidos.map(|ms| ms as u64))
        .con_contexto(contexto)
    }
}
