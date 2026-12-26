# Tabuada do 7

Programa em Rust que imprime a tabuada do 7, de 1 a 5. Quando o resultado é par, a linha recebe a marcação `(par)`.

## Como executar

Com o Cargo, dentro da pasta do projeto:

```bash
cargo run
```

Ou compilando direto com o `rustc`:

```bash
rustc main.rs -o tabuada
./tabuada
```

No Windows, execute `tabuada.exe`.

## Saída esperada

```
7 x 1 = 7
7 x 2 = 14 (par)
7 x 3 = 21
7 x 4 = 28 (par)
7 x 5 = 35
```

## Como funciona

**`linha_da_tabuada(numero: u32, vezes: u32) -> String`**
Calcula o produto de `numero` por `vezes` e devolve a linha inteira já formatada. Se o produto for par (`resultado % 2 == 0`), a linha recebe `(par)` no final. A função sempre devolve uma `String`, por isso os dois ramos do `if` (com e sem `(par)`) são obrigatórios.

**`main`**
Repete o laço `for vezes in 1..=5`, chama a função com `7` e cada valor de `vezes`, e imprime a linha devolvida.

## Conceitos praticados

- Funções com parâmetros tipados e valor de retorno
- `if` como expressão, que produz um valor
- `format!` para montar uma `String` sem imprimir
- `for` com intervalo inclusivo (`1..=5`)
- Tipos inteiros sem sinal (`u32`)

## Observações

Ao testar a regra de paridade com outros números, vale lembrar que ela foi feita sobre o resultado, não sobre o multiplicador. Assim, a marcação `(par)` continua correta mesmo se o número base for par.
