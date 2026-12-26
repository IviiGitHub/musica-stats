#[derive(Debug)]
pub enum ErrorImportacion {
    Lectura(std::io::Error),
    Formato(serde_json::Error),
}

impl From<std::io::Error> for ErrorImportacion {
    fn from(e: std::io::Error) -> Self {
        ErrorImportacion::Lectura(e)
    }
}
impl From<serde_json::Error> for ErrorImportacion {
    fn from(e: serde_json::Error) -> Self {
        ErrorImportacion::Formato(e)
    }
}
