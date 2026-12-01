# Measure control-flow graph complexity

Report reachable nodes, edges and the cyclomatic number for a single-entry control-flow graph with one reachable sink. Repeated edges count once and disconnected nodes do not contribute.

## Input

Use `entry NODE` and `edge FROM TO`. Include explicit exit edges so the reachable graph has exactly one sink.

## Run

```sh
cargo run --locked < examples/input.txt
```

Expected stdout:

```text
nodes=4 edges=4 cyclomatic=2
```

Run the tests with `cargo test --locked`.

## Current scope

The metric operates on submitted control-flow edges. Atto source parsing and algorithmic bounds are future work.

## Input limits

Standard input is limited to 1 MiB.
