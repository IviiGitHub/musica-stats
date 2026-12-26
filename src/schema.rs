// @generated automatically by Diesel CLI.

diesel::table! {
    reproducciones (id) {
        id -> Integer,
        fecha -> Timestamp,
        ms_reproducidos -> BigInt,
        cancion -> Text,
        artista -> Text,
    }
}
