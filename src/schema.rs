// @generated automatically by Diesel CLI.

diesel::table! {
    reproducciones (id) {
        id -> Integer,
        servicio -> Text,
        fecha -> Timestamp,
        cancion -> Text,
        artista -> Text,
        album -> Nullable<Text>,
        ms_reproducidos -> Nullable<BigInt>,
        id_externo -> Nullable<Text>,
        plataforma -> Nullable<Text>,
        pais -> Nullable<Text>,
        inicio -> Nullable<Text>,
        fin -> Nullable<Text>,
        aleatorio -> Nullable<Bool>,
        salteada -> Nullable<Bool>,
        sin_conexion -> Nullable<Bool>,
        privada -> Nullable<Bool>,
    }
}
