use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct CreatePayload {
    pub url: String,
    pub alias: Option<String>,
}
