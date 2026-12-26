# Tabuada do 7

A Rust program that prints the 7 times table from 1 to 5, marking even results with `(par)`.

## How to run

With Cargo (inside the project folder):

```bash
cargo run
```

Or compile directly with `rustc`:

```bash
rustc main.rs -o tabuada
./tabuada
```

On Windows, run `tabuada.exe`.

## Expected output

```
7 x 1 = 7
7 x 2 = 14 (par)
7 x 3 = 21
7 x 4 = 28 (par)
7 x 5 = 35
```

## How it works

- `linha_da_tabuada(numero, vezes)` multiplies the two numbers and returns the full line as a `String`. It adds `(par)` when the result is even.
- `main` loops from 1 to 5 and prints each line.

## Concepts practiced

- Functions with typed parameters (`u32`) and return values (`String`)
- `if` as an expression
- `format!` to build a `String`
- `for` loops with an inclusive range (`1..=5`)
