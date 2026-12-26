fn linha_da_tabuada(numero: u32, vezes: u32) -> String {
    let resultado = numero * vezes;
    if resultado % 2 == 0 {
        format!("{} x {} = {} (par)", numero, vezes, resultado)
    } else {
        format!("{} x {} = {}", numero, vezes, resultado)
    }
}

fn main() {
    for vezes in 1..=5 {
        println!("{}", linha_da_tabuada(7, vezes));
    }
}
