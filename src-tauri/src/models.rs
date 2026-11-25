use serde:: {Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Task {
    pub id: i64,
    pub title: String,
    pub completed: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Filter {
    #[default]
    All,
    Active,
    Completed,
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct Counts {
    pub total: i64,
    pub pending: i64,
    pub completed: i64,
}

#[derive(Debug, Serialize)]
pub struct Board {
    pub tasks: Vec<Task>,
    pub counts: Counts,
}