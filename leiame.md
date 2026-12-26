# Learning

Um repositório para organizar meus estudos da engenharia da computação: exercícios, experimentos e anotações, principalmente em Rust. Cada pasta é um estudo independente.

> Read in English: [README.md](README.md).

## Como funciona

Cada exercício fica na sua própria pasta e é um projeto Cargo separado. Entre na pasta antes de rodar qualquer coisa:

```bash
cd nome-da-pasta
cargo run
```

A raiz deste repositório não é um projeto Cargo, então `cargo run` não funciona aqui.

## Convenções

- Nomes de pasta em minúsculas, sem acentos, com `_` ou `-` entre as palavras.
- Cada pasta é independente, com o próprio `Cargo.toml` e `src/`.
- Arquivos compilados (`target/`) ficam fora do Git.
