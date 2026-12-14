use std::io;
use rand::RngExt;

fn main() {
    println!("Guessing Game\n Tema: Animal");
    let animals = [
        "cachorro", "gato", "elefante", "leão", "tigre", "girafa", "macaco", "panda", "coelho",
        "urso",
    ];
    let mut rng = rand::rng();
    let secret_animal = animals[rng.random_range(0..animals.len())];
    println!("Adivinhe o animal secreto: ");
    let num_tentativas = 3;
    for tentativa in 1..=num_tentativas {
        let mut guess = String::new();
        if let Err(_) = io::stdin().read_line(&mut guess) {
            println!("Erro ao ler a entrada. Tente novamente.");
            continue;
        }
        let guess = guess.trim().to_lowercase();
        if guess == secret_animal {
            println!("Parabéns! Você adivinhou o animal secreto: {}.", secret_animal);
            return;
        } else {
            println!("Errado! Tentativa {}/{}.", tentativa, num_tentativas);
            if tentativa == num_tentativas {
                println!("Suas tentativas acabaram! O animal era {}.", secret_animal);
            }
        }
    }
}