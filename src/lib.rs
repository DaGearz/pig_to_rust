use std::io;
use rand::prelude::*;
use crate::players::Player;

pub const MAX_SCORE: i32 = 50;

pub mod players{
    #[derive(Debug)]
    pub struct Player{
        pub name: String,
        pub score: i32,
    }

    impl Player {
        pub fn new(name: String)-> Self{
            Self{
                name,
                score: 0,
            }
        }
    }
}

pub fn start_game() -> i32 {
    println!("Welcome to the PIG Game.");
    println!("Enter the number of players (2-4)");

    let num_players: i32;

    loop {
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        let parsed: i32 = input.trim().parse().expect("not a valid number");

        if parsed >= 2 && parsed <= 4 {
            num_players = parsed;
            println!("You picked {} players", num_players);
            return num_players;
        } else {
            println!("Must be between 2 and 4 players");
        }
    }
}


pub fn create_scores(num_players: i32) -> Vec<Player>{
    let mut player_scores: Vec<Player> = Vec::new();

    for i in 0..num_players {
         let name = format!("Player{}", i+1);
         player_scores.push(Player::new(name));
    }
    player_scores
}

pub fn roll() -> i32 {
    let min_value = 1;
    let max_value = 6;
    let mut rng = rand::rng();
    let roll = rng.random_range(min_value..=max_value);
    roll
}

