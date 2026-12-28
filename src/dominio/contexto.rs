macro_rules! enum_de_texto {
    ($nombre:ident { $($variante:ident => $texto:literal),+ $(,)? } si_no $otro:ident) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum $nombre {
            $($variante),+
        }

        impl $nombre {
            pub fn como_texto(self) -> &'static str {
                match self {
                    $(Self::$variante => $texto),+
                }
            }

            pub fn desde_texto(texto: &str) -> Self {
                match texto {
                    $($texto => Self::$variante,)+
                    _ => Self::$otro,
                }
            }
        }
    };
}

enum_de_texto!(Servicio {
    Spotify => "spotify",
    AppleMusic => "apple_music",
    YouTubeMusic => "youtube_music",
    Desconocido => "desconocido",
} si_no Desconocido);

enum_de_texto!(Plataforma {
    Celular => "celular",
    Computadora => "computadora",
    Otra => "otra",
} si_no Otra);

enum_de_texto!(Inicio {
    Elegida => "elegida",
    Automatica => "automatica",
    Salto => "salto",
    Otro => "otro",
} si_no Otro);

enum_de_texto!(Fin {
    Completa => "completa",
    Salteada => "salteada",
    Interrumpida => "interrumpida",
    Otro => "otro",
} si_no Otro);

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Contexto {
    pub id_externo: Option<String>,
    pub plataforma: Option<Plataforma>,
    pub pais: Option<String>,
    pub inicio: Option<Inicio>,
    pub fin: Option<Fin>,
    pub aleatorio: Option<bool>,
    pub salteada: Option<bool>,
    pub sin_conexion: Option<bool>,
    pub privada: Option<bool>,
}
