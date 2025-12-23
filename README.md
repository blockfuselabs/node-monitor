# Node Monitor

Ethereum node monitoring tool written in Rust using [ethrex](https://github.com/lambdaclass/ethrex).

## Features

- Detect chain splits and forks across multiple nodes
- Monitor RPC nodes, Infura, Alchemy, and Etherscan
- Automatic checking for known client vulnerabilities
- Real-time web dashboard
- Optional InfluxDB integration for metrics
- Efficient parallel polling with rate limiting

## Project Structure

```
node-monitor/
├── cmd/node-monitor/          # Main binary
├── crates/
│   ├── common/                # Shared types, config, errors
│   ├── node/                  # Node trait and RPC implementations
│   ├── storage/               # Block header cache
│   ├── monitoring/            # Core monitoring and fork detection
│   ├── vulnerability/         # Vulnerability checking
│   ├── metrics/               # Metrics reporting
│   └── rpc/                   # Web server and API
└── www/                       # Frontend files
```

## Getting Started

### Prerequisites

- Rust 1.75+ (edition 2021)
- RocksDB (via system package manager)

### Building

```bash
# Build all crates
make build

# Run tests
make test

# Run with example config
make run
```

### Configuration

Copy the example configuration:

```bash
cp config.toml.example config.toml
```

Edit `config.toml` to add your RPC endpoints:

```toml
reload_interval = "10s"
server_address = "0.0.0.0:8080"
chain_name = "Mainnet"

[[clients]]
  kind = "rpc"
  url = "http://localhost:8545"
  name = "geth-local"
```

### Running

```bash
cargo run --bin node-monitor config.toml
```

Access the dashboard at: http://localhost:8080


### Running Tests

```bash
cargo test --all
```

### Code Style

```bash
# Format code
make fmt

# Run clippy
make clippy
```

## Key Dependencies

- ethrex - Ethereum primitives and RPC client
- tokio - Async runtime
- axum - Web framework
- rocksdb - Block header storage
- governor - Rate limiting

## License

MIT

## Contributing

This is a BlockFuse Labs project. Contributions welcome!

1. Implement TODOs
2. Add tests
3. Update documentation
4. Submit PR
