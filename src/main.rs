use chrono::{NaiveDate, NaiveDateTime};
use reqwest::{self, header::USER_AGENT};
use serde::Deserialize;
use std::io::{self, Write};

//Need struct with Deserialize implemented to parse api response to JSON
//var name and type need to actually match the API response data.
#[derive(Deserialize, Debug)]
struct Archive {
    archives: Vec<String>,
}

#[derive(Deserialize, Debug)]
struct GamesInMonthJSON {
    games: Vec<Game>,
}

#[derive(Deserialize, Debug)]
struct Game {
    url: String,
    pgn: String,
    time_control: String,
    end_time: u64,
    rated: bool,
    tcn: String,
    uuid: String,
    initial_setup: String,
    fen: String,
    time_class: String,
    rules: String,
    white: Player,
    black: Player,
    eco: String,
}

#[derive(Default, Debug)]
struct PGN {
    event: String,
    site: String, //url
    date: NaiveDate,
    round: String,
    white: String, //Player
    black: String, //Player
    result: String,
    currentposition: String, //FEN
    timezone: String,        //Check chrono for timezone
    eco: String,
    ecourl: String, //url
    utcdate: NaiveDate,
    utctime: String, //Check chrono for time
    whiteelo: u16,
    blackelo: u16,
    timecontrol: String,
    termination: String,
    starttime: String, //Check chrono for time
    enddate: NaiveDate,
    endtime: String, //Check chrono for time
    link: String,    // url
    moves: String,
}

#[derive(Deserialize, Debug)]
struct Player {
    rating: usize,
    result: String,
    #[serde(rename = "@id")]
    id: String,
    username: String,
    uuid: String,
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
    let res = match get_monthly_archives(username) {
        Ok(r) => r,
        Err(e) => panic!("{e:?}"),
    };

    //API response info, different from body data
    println!("{res:#?}");

    //Parse body data to json format and pretty print
    let archives: Archive = res.json().expect("Could not unwrap to JSON");
    println!();
    println!("{:#?}", archives.archives);

    let games_res = get_completed_games(archives);

    let mut all_games: Vec<GamesInMonthJSON> = Vec::new();
    for res in games_res {
        let res = match res {
            Ok(r) => r,
            Err(e) => panic!("{e:?}"),
        };

        all_games.push(res.json().expect("Could not unwrap games to JSON"));
    }
    let mut sample_game = all_games.first().unwrap().games.first().unwrap();
    println!("{:#?}", sample_game);
    println!("{:#?}", sample_game.pgn);
    let sample_pgn: PGN = parse_pgn(&sample_game.pgn);
    println!("{:#?}", sample_pgn);
}

//takes username and queries API for archive of months with game data... each month can be used in a seperate call to get all games played for that month.
fn get_monthly_archives(username: String) -> Result<reqwest::blocking::Response, reqwest::Error> {
    let client = reqwest::blocking::Client::new(); //Create new client so we can pass headers and not get blocked by chess.com

    let res = client
        .get(format!(
            "https://api.chess.com/pub/player/{username}/games/archives"
        ))
        .header(
            USER_AGENT,
            "AllTheRightMoves V0.1 (username: lvcajet, contact: softwareljb@gmail.com)",
        )
        .send();

    res
}

fn get_completed_games(
    archives: Archive,
) -> Vec<Result<reqwest::blocking::Response, reqwest::Error>> {
    let mut game_res: Vec<Result<reqwest::blocking::Response, reqwest::Error>> = Vec::new();
    for month in archives.archives {
        let client = reqwest::blocking::Client::new(); //Create new client so we can pass headers and not get blocked by chess.com

        let res = client
            .get(month)
            .header(
                USER_AGENT,
                "AllTheRightMoves V0.1 (username: lvcajet, contact: softwareljb@gmail.com)",
            )
            .send();

        game_res.push(res);
    }
    game_res
}

fn parse_pgn(pgn_str: &str) -> PGN {
    let mut pgn = PGN::default();
    for line in pgn_str.lines() {
        let line = line.replace(&['[', ']', '"'][..], "");
        println!("{}", line);
        if let Some((key, data)) = line.split_once(' ') {
            match key {
                "Event" => pgn.event = data.to_string(),
                "Site" => pgn.site = data.to_string(),
                "Date" => pgn.date = parse_date(data).unwrap(),
                "Round" => pgn.round = data.to_string(),
                "White" => pgn.white = data.to_string(),
                "Black" => pgn.black = data.to_string(),
                "Result" => pgn.result = data.to_string(),
                "CurrentPosition" => pgn.currentposition = data.to_string(),
                "Timezone" => pgn.timezone = data.to_string(),
                "ECO" => pgn.eco = data.to_string(),
                "ECOUrl" => pgn.ecourl = data.to_string(),
                "UTCDate" => pgn.utcdate = parse_date(data).unwrap(),
                "UTCTime" => pgn.utctime = data.to_string(),
                "WhiteElo" => pgn.whiteelo = data.parse::<u16>().unwrap(),
                "BlackElo" => pgn.blackelo = data.parse::<u16>().unwrap(),
                "TimeControl" => pgn.timecontrol = data.to_string(),
                "Termination" => pgn.termination = data.to_string(),
                "StartTime" => pgn.starttime = data.to_string(),
                "EndDate" => pgn.enddate = parse_date(data).unwrap(),
                "EndTime" => pgn.endtime = data.to_string(),
                "Link" => pgn.link = data.to_string(),
                "1." => pgn.moves = format!("{} {}", "1.", data.to_string()),
                _ => println!("Unprocessed line: {}", line),
            }
        }
    }
    pgn
}

fn parse_date(date_str: &str) -> Option<NaiveDate> {
    let mut p = date_str.split('.');
    NaiveDate::from_ymd_opt(
        p.next()?.parse().ok()?,
        p.next()?.parse().ok()?,
        p.next()?.parse().ok()?,
    )
}
