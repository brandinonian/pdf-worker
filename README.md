# PDF Worker

A Rust-based worker service that consumes messages from RabbitMQ, processes them, and publishes responses.

## Quick Start

```bash
# Start services
docker-compose up -d

# View logs
docker-compose logs -f worker

# Stop services
docker-compose down
```

## Access Management Dashboard

Open http://localhost:15672 in your browser
- Username: `admin`
- Password: `admin`

## Development

```bash
# Run locally
cargo run

# Build
cargo build --release

# Run tests
cargo test
```

## Configuration

Environment variables:
- `RABBITMQ_URL`: RabbitMQ connection string (default: `amqp://guest:guest@localhost:5672/%2f`)
- `INPUT_QUEUE`: Input queue name (default: `input_queue`)
- `OUTPUT_QUEUE`: Output queue name (default: `output_queue`)
- `RUST_LOG`: Logging level (default: `info`)

## Testing the Worker

Send a test message to RabbitMQ:

```bash
# Using rabbitmqadmin (install from management UI)
rabbitmqadmin publish exchange=amq.default routing_key=input_queue payload='{"id":"test1","data":"hello world"}'
```

Or use the Management UI to publish messages directly.
