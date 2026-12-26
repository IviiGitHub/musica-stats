#[derive(Debug)]
pub enum ErrorRepositorio {
    Conexion(diesel::ConnectionError),
    Migracion(Box<dyn std::error::Error + Send + Sync>),
    Consulta(diesel::result::Error),
}

impl From<diesel::result::Error> for ErrorRepositorio {
    fn from(e: diesel::result::Error) -> Self {
        ErrorRepositorio::Consulta(e)
    }
}
