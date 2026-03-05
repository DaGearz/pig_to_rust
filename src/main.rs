
use std::io;

use pig::{start_game, MAX_SCORE, roll, create_scores};

use pig::players::Player;







fn main() {
    let num_players = start_game();
    let mut player_scores = create_scores(num_players);

    println!("{player_scores:?}");
    
    

    while player_scores.iter().map(|p| p.score).max().unwrap() < MAX_SCORE {
        for i in 0..player_scores.len() {
            println!("{} turn", player_scores[i].name);
            let mut current_score: i32 = 0;
            loop {
                let mut should_roll: String = String::new();

                println!("Would you like to roll \"y\" or \"n\"");

                io::stdin()
                    .read_line(&mut should_roll)
                    .expect("please input valid letter");

                let should_roll = should_roll.trim().to_lowercase();
                if should_roll != "y" {
                    break;
                }

                let value = roll();
                if value == 1 {
                    println!("You rolled a 1! Turn done!");
                    current_score = 0;
                    break;
                } else {
                    current_score += value;
                    println!("You rolled a {value}");
                }

                println!("Your current score is {current_score}");
            }

            player_scores[i].score += current_score;
            println!("Your total score = {}", player_scores[i].score);
        }
    }
}


