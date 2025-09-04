use std::io;
use std::cmp::Ordering;

use rand::Rng;

fn main() {
    println!("Guess the number!");

    println!("Choose a number: ");

    let mut guess = String::new();
    let secret_number = rand::rng().random_range(1..=100);

    io::stdin().read_line(&mut guess).expect("Failed to read line.");

    let guess: i32 = guess.trim().parse().expect("Please type a number!");

    println!("You guessed: {guess}");

    match guess.cmp(&secret_number) {
        Ordering::Greater => println!("Too big!"),
        Ordering::Equal => println!("You win!"),
        Ordering::Less => println!("Too small!"),
    }
}
