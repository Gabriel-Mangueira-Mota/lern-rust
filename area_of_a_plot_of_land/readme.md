## AREA OF A PLOT OF LAND

This program has a simple purpose: calculate the area of a plot of land.

### HOW DOES IT WORK?

1. The `main` function defines two values, which are sent to the function responsible for the calculation.
2. The function calculates the area of a square or rectangle.
3. The result is displayed in the terminal in this format: `Área: comprimento X largura = área`.
4. The program ends the execution.

#### *THE PROGRAM HAS TWO VALUES*

In the `main` function, the variables `comprimento` and `largura` are declared, both of the integer type `u32`.
This type is used for safety, since a negative area cannot be calculated.
All variables are integers and do not accept floating-point values (*float*), such as `10.5`, `2.5` or `1.3`.

#### *CALCULATION*

The `formula_area()` function receives the values through its parameters.
The calculation is done inside the function (`comprimento * largura`), which returns the result as `u32`.

```rust
fn formula_area(comprimento: u32, largura: u32) -> u32 {
    comprimento * largura
}
```

#### *OUTPUT (PRINT)*

The result is returned to the `main` function, which displays it in the terminal.
Example output:
`Área: 8 X 25 = 200`

#### *ENDING*

The program ends correctly when the values are within the limits.

The program **does not compile** if `comprimento` or `largura` receives a negative value, because the `u32` type does not accept negative numbers.

The program **overflows** during execution, in debug mode (`cargo run`), if the result of `comprimento * largura` exceeds the `u32` limit, which is 4,294,967,295. In release mode (`cargo run --release`), the overflow does not produce an error, and the result is incorrect.
