use serde :: {Serialize, Serializer};

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("Dicha tarea no existe")]
    NotFound,

    #[error("El titulo no puede estar vacio")]
    EmptyTitle,

    #[error("estado interno bloqueado")]
    Lock,

    #[error("Error de base de datos: {0}")]
    Db(#[from] rusqlite::Error),
    
    #[error("ruta invalida: {0}")]
    Path(String),
}

impl Serialize for AppError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

