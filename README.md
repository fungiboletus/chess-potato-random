# chess-potato-random

A UCI-compatible chess engine written in Rust that returns a random legal move.

## What it does

This engine selects a random move from the list of UCI legal moves.

## Usage

```bash
cargo run

# or

cargo build --release
```

Then communicate via UCI protocol commands (uci, position, go, quit, etc).

## License

WTFPL
