/*
By: <Seren Greig>
Date: 2026-04-27
Program Details: <A program to determine the star rating of a fergusonball team.>
*/

use std::io;
fn main() {
    let mut teamstats = 0;

    let mut playersinput = String::new();
    io::stdin().read_line(&mut playersinput).expect("");
    let players: i32 = playersinput.trim().parse().expect("");

    for _ in 0..players {
        let mut num = String::new();
        io::stdin().read_line(&mut num).expect("");
        let points: i32 = num.trim().parse().expect("");

        let mut badnum = String::new();
        io::stdin().read_line(&mut badnum).expect("");
        let fouls: i32 = badnum.trim().parse().expect("");

        let rating = points * 5 - fouls * 3;

        if rating > 40 {
            teamstats = teamstats + 1;
        }
    }
    if teamstats == players {
        println!("{}+", teamstats)
    } else {
        println!("{}", teamstats)
    }
}
