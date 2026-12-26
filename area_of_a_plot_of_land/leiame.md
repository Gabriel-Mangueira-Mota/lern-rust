## ÁREA DE UM TERRENO

Este programa tem uma função simples: calcular a área de um terreno.

### COMO FUNCIONA?

1. Na função `main`, são definidos dois valores, que são enviados para a função responsável pelo cálculo.
2. A função calcula a área de um quadrado ou retângulo.
3. O resultado é exibido no terminal no formato: `Área: comprimento X largura = área`.
4. O programa encerra a execução.

#### *O PROGRAMA POSSUI DOIS VALORES*

Na função `main`, são declaradas as variáveis `comprimento` e `largura`, ambas do tipo inteiro `u32`.
Esse tipo é usado por segurança, já que não é possível calcular uma área negativa.
Todas as variáveis são inteiras e não aceitam valores de ponto flutuante (*float*), como `10.5`, `2.5` ou `1.3`.

#### *CÁLCULO*

A função `formula_area()` recebe os valores por meio de seus parâmetros.
O cálculo é feito dentro da função (`comprimento * largura`), que retorna o resultado em `u32`.

```rust
fn formula_area(comprimento: u32, largura: u32) -> u32 {
    comprimento * largura
}
```

#### *EXIBIÇÃO (PRINT)*

O resultado é devolvido para a função `main`, que o exibe no terminal.
Exemplo de saída:
`Área: 8 X 25 = 200`

#### *FINALIZAÇÃO*

O programa finaliza corretamente quando os valores estão dentro dos limites.

O programa **não compila** se `comprimento` ou `largura` receberem um valor negativo, pois o tipo `u32` não aceita números negativos.

O programa **estoura** (*overflow*) durante a execução, em modo de depuração (`cargo run`), se o resultado de `comprimento * largura` ultrapassar o limite do `u32`, que é 4.294.967.295. Em modo de liberação (`cargo run --release`), o estouro não gera erro, e o resultado sai incorreto.
