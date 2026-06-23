# codesook-omp

## Build locally

```bash
cargo build --release
```

## Run the editor

From this repo:

```bash
cargo run
```

After building:

```bash
./target/release/codesook-omp
```

## Config path

`~/.config/codesook-omp/config.json`

## Normal workflow

Run `codesook-omp`, change fields, press `s` to save, press `q` to quit, then run or reload OMP.

## Manual local extension checks

Prompt border plugin install:

```bash
omp plugin install /absolute/path/to/omp-prompt-border-style
```

Welcome screen extension load:

```bash
omp -e /absolute/path/to/omp-welcome-screen
```
