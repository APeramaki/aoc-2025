# Advent of Code 2025

Solutions for [Advent of Code 2025](https://adventofcode.com/2025) in Rust.

## Structure

This is a Cargo workspace with a separate binary for each day's challenge.

## Getting Started

For each new day:

```bash
# Copy the template
cp -r template dayXX

# Update dayXX/Cargo.toml with the correct day number
# Add dayXX to workspace members in Cargo.toml
```

## Running Solutions

```bash
# Run a specific day
cargo run --bin day01

# Run tests for a specific day
cargo test --bin day01

# Run all tests
cargo test
```