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

## Install with npm

```bash
npm i -g @codesook/codesook-omp
codesook-omp
```

## Install with mise

```bash
mise use -g github:codesook/codesook-omp
codesook-omp
```

If autodetection fails:

```bash
mise use -g 'github:codesook/codesook-omp[matching=aarch64-apple-darwin]'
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
