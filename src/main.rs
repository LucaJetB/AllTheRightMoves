use std::{io::{self, Write}};
use reqwest::{self, header::USER_AGENT};
use serde::Deserialize;

//Need struct with Deserialize implemented to parse api response to JSON
//var name and type need to actually match the API response data.
#[derive(Deserialize, Debug)]
struct Archive {
    archives: Vec<String>,
}

fn main() {
    print!("Enter username to populate: ");
    io::stdout().flush().expect("Error flushing stdout"); //stdout needs to be flushed to ensure print output occurs before waiting for stdin read

    let mut username = String::new();
    //standard read stdin to some string
    io::stdin()
        .read_line(&mut username)
        .expect("Failed to read username"); 

    //Match result of API call.
    let res = match get_game_info(username) {
        Ok(r) => r,
        Err(e) => panic!("{e:?}"),
    };

    //API response info, different from body data
    println!("{res:?}");

    //Parse body data to json format and pretty print
    let as_json: Archive = res.json().expect("Could not unwrap to JSON");
    println!();
    println!("{:#?}", as_json.archives);

}

//takes username and queries API for archive of months with game data... each month can be used in a seperate call to get all games played for that month.
fn get_game_info(username: String) -> Result<reqwest::blocking::Response, reqwest::Error> {
    let client = reqwest::blocking::Client::new(); //Create new client so we can pass headers and not get blocked by chess.com

    let res = client
        .get(format!("https://api.chess.com/pub/player/{username}/games/archives"))
        .header(USER_AGENT, "AllTheRightMoves V0.1 (username: lvcajet, contact: softwareljb@gmail.com)")
        .send();

    res
}