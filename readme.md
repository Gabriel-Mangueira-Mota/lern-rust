# Learning

A repository for organizing my computer engineering studies: exercises, experiments and notes, mostly in Rust. Each folder is an independent study.

> Leia em português em [LEIAME.md](LEIAME.md).

## How it works

Each exercise lives in its own folder and is a separate Cargo project. Enter the folder before running anything:

```bash
cd nome-da-pasta
cargo run
```

The root of this repository is not a Cargo project, so `cargo run` does not work here.

## Conventions

- Folder names are lowercase, without accents, using `_` or `-` between words.
- Each folder is self-contained, with its own `Cargo.toml` and `src/`.
- Compiled files (`target/`) are ignored by Git.
