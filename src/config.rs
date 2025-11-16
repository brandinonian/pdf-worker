use std::env;

pub struct Config {
    pub rabbitmq_url: String,
    pub input_queue: String,
    pub output_queue: String,
    pub rust_log: String,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            rabbitmq_url: env::var("RABBITMQ_URL")
                .unwrap_or_else(|_| "amqp://guest:guest@localhost:5672/%2f".to_string()),
            input_queue: env::var("INPUT_QUEUE").unwrap_or_else(|_| "input_queue".to_string()),
            output_queue: env::var("OUTPUT_QUEUE").unwrap_or_else(|_| "output_queue".to_string()),
            rust_log: env::var("RUST_LOG").unwrap_or_else(|_| "info".to_string()),
        }
    }
}
