#!/bin/sh
set -e
cargo check --workspace
cargo test --workspace
