DROP TABLE reproducciones;
CREATE TABLE reproducciones (
    id INTEGER PRIMARY KEY NOT NULL,
    fecha TIMESTAMP NOT NULL,
    ms_reproducidos BIGINT NOT NULL,
    cancion TEXT NOT NULL,
    artista TEXT NOT NULL,
    UNIQUE (fecha, cancion, artista)
);
