``` rust
fn main() {
    println!("Digite um número: ");
    let mut entrada = String::new();
    std::io::stdin()
        .read_line(&mut entrada)
        .unwrap();
    let numero: i32 = entrada.trim().parse().expect("Digite um número válido");

    if numero % 2 == 0 {
        println!("O número {} é par.", numero);
    } else {
        println!("O número {} é ímpar.", numero);
    }

}
```