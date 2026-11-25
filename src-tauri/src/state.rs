use std::sync::Arc;

use crate::repository::TaskRepository;

pub struct AppState {
    pub repo: Arc<dyn TaskRepository>,
}