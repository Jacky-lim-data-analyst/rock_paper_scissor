
use std::io;
use rand::prelude::*;
use std::collections::HashMap;

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
enum Choice {
    Scissor,
    Paper,
    Rock,
}

#[derive(Debug, PartialEq, Eq, Hash)]
enum Result {
    Win,
    Lose,
    Tie,
}

const CHOICES: [Choice; 3] = [Choice::Scissor, Choice::Paper, Choice::Rock];

impl Choice {
    fn from_input(input: &str) -> Option<Choice> {
        match input.to_ascii_lowercase().as_str() {
            "s" => Some(Choice::Scissor),
            "p" => Some(Choice::Paper),
            "r" => Some(Choice::Rock),
            _ => None,
        }
    }

    fn versus(&self, other: &Choice) -> Result {
        match (self, other) {
            (Choice::Paper, Choice::Rock)
            | (Choice::Rock, Choice::Scissor)
            | (Choice::Scissor, Choice::Paper) => Result::Win,
            (a, b) if a == b => Result::Tie,
            _ => Result::Lose,
        }
    }
}

fn main() {
    println!("Welcome to rock, paper, scissor game!");
    
    // initialize in-memory store for game results
    let mut results = HashMap::from([
        (Result::Win, 0u32),
        (Result::Lose, 0u32),
        (Result::Tie, 0u32),
    ]);

    loop {
        println!("Make your move: S [scissor], P [paper], R [rock]");
        // computer makes move stealthily
        let mut rng = rand::rng();
        let move_index = rng.random_range(0..=2);
        let computer_choice = CHOICES[move_index];

        let mut input = String::new();

        if io::stdin().read_line(&mut input).is_err() {
            println!("Error reading user input");
            continue;
        }

        let input = input.trim();

        if input.eq_ignore_ascii_case("q") {
            println!("Bye");
            break;
        }

        match Choice::from_input(input) {
            None => println!("Invalid input, try again!"),
            Some(user_choice) => {
                let outcome = user_choice.versus(&computer_choice);
                let message = match outcome {
                    Result::Win => "You win!",
                    Result::Lose => "You lose!",
                    Result::Tie => "Tie!",
                };
                results.entry(outcome).and_modify(|v| *v += 1);

                println!("{} Computer choice: {:?}, your choice: {:?}", message, computer_choice, user_choice);
            }
        }
    }

    println!("==Results==");
    // print out results
    for (key, value) in &results {    
        println!("{:?}: {}", key, value);
    }

}
