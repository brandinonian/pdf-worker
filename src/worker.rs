use futures_lite::StreamExt;
use lapin::options::{
    BasicAckOptions, BasicConsumeOptions, BasicPublishOptions, QueueDeclareOptions,
};
use lapin::types::FieldTable;
use lapin::{BasicProperties, Channel, Connection, ConnectionProperties, Consumer};

use crate::config::Config;
use crate::message::{InputMessage, OutputMessage};

pub struct Worker {
    channel: Channel,
    input_queue: String,
    output_queue: String,
}

impl Worker {
    pub async fn new(config: &Config) -> Result<Worker, Box<dyn std::error::Error>> {
        let conn =
            Connection::connect(&config.rabbitmq_url, ConnectionProperties::default()).await?;

        let channel = conn.create_channel().await?;

        channel
            .queue_declare(
                &config.input_queue,
                QueueDeclareOptions {
                    durable: true,
                    ..Default::default()
                },
                FieldTable::default(),
            )
            .await?;

        channel
            .queue_declare(
                &config.output_queue,
                QueueDeclareOptions {
                    durable: true,
                    ..Default::default()
                },
                FieldTable::default(),
            )
            .await?;

        Ok(Self {
            channel,
            input_queue: config.input_queue.clone(),
            output_queue: config.output_queue.clone(),
        })
    }

    pub async fn start(&self) -> Result<(), Box<dyn std::error::Error>> {
        let mut consumer: Consumer = self
            .channel
            .basic_consume(
                &self.input_queue,
                "worker",
                BasicConsumeOptions::default(),
                FieldTable::default(),
            )
            .await?;

        while let Some(delivery_result) = consumer.next().await {
            match delivery_result {
                Ok(delivery) => {
                    let message_data = String::from_utf8_lossy(&delivery.data);
                    println!("Message received: {}", message_data);

                    // parse input message
                    match serde_json::from_str::<InputMessage>(&message_data) {
                        Ok(input_msg) => {
                            let _ = input_msg;
                            println!("data: {}", input_msg.data);

                            delivery
                                .acker
                                .ack(BasicAckOptions::default())
                                .await
                                .expect("Failed to ack");

                            // do stuff with the data

                            let output_msg = OutputMessage {
                                id: input_msg.id,
                                data: input_msg.data,
                            };

                            let payload = serde_json::to_vec(&output_msg)
                                .expect("Failed to serialize output message");

                            self.channel
                                .basic_publish(
                                    "".into(),
                                    &self.output_queue,
                                    BasicPublishOptions::default(),
                                    &payload,
                                    BasicProperties::default(),
                                )
                                .await?;
                        }
                        Err(e) => {
                            eprintln!("Failed to parse message data: {}", e);
                        }
                    }
                }
                Err(e) => {
                    eprintln!("Failed to receiving message: {}", e);
                }
            }
        }

        Ok(())
    }
}
