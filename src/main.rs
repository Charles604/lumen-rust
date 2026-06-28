fn soma(a: i32, b: i32) -> i32 {
    a + b
}

fn multiplicacao(a: i32, b: i32) -> i32 {
    a * b
}

fn main() {
    println!("Projeto Rust moderno do Charles");
    println!("Soma: {}", soma(8, 5));
    println!("Multiplicacao: {}", multiplicacao(6, 7));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn testa_soma() {
        assert_eq!(soma(8, 5), 13);
    }

    #[test]
    fn testa_multiplicacao() {
        assert_eq!(multiplicacao(6, 7), 42);
    }
}
