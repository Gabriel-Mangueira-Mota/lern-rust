fn formula_area(comprimento: u32, largura: u32) -> u32 {
    comprimento * largura
}

fn main() {
    let comprimento: u32 = 8;
    let largura: u32 = 25;
    let area: u32 = formula_area(comprimento, largura);
    println!("Área: {} X {} = {}", comprimento, largura, area);
}
