```fn celsius(temperature: f64) -> f64 {
    (temperature * 9.0 / 5.0) + 32.0
}

fn main() {
    println!("Digite a temperatura em Celsius:");
    let mut input = String::new();
    std::io::stdin()
    .read_line(&mut input)
    .unwrap();
    let temperature: f64 = input.trim().parse().unwrap();
    let fahrenheit = celsius(temperature);
    println!("A temperatura em Fahrenheit é: {:.2}", fahrenheit);

}
```