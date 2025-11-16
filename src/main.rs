use crate::worker::Worker;

mod config;
mod message;
mod worker;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cfg = config::Config::from_env();

    println!(
        "Config: {}, {}, {}",
        cfg.rabbitmq_url, cfg.input_queue, cfg.output_queue
    );

    let worker = Worker::new(&cfg).await?;
    worker.start().await?;

    Ok(())
}
