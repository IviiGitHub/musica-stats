-- Se recrea la tabla: el historial se vuelve a importar desde los archivos originales.
DROP TABLE reproducciones;
CREATE TABLE reproducciones (
    id INTEGER PRIMARY KEY NOT NULL,
    servicio TEXT NOT NULL,
    fecha TIMESTAMP NOT NULL,
    cancion TEXT NOT NULL,
    artista TEXT NOT NULL,
    album TEXT,
    ms_reproducidos BIGINT,
    id_externo TEXT,
    plataforma TEXT,
    pais TEXT,
    inicio TEXT,
    fin TEXT,
    aleatorio BOOLEAN,
    salteada BOOLEAN,
    sin_conexion BOOLEAN,
    privada BOOLEAN,
    UNIQUE (servicio, fecha, cancion, artista)
);
