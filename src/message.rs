use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct InputMessage {
    pub id: String,
    pub data: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct OutputMessage {
    pub id: String,
    pub data: String,
}
