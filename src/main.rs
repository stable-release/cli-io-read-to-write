use std::{
    env,
    io::{self, BufReader},
    process,
};

struct Config {
    pub input: String,
}

impl Config {
    pub fn build(mut args: impl Iterator<Item = String>) -> Result<Config, &'static str> {
        let input = match args.next() {
            Some(arg) => arg,
            None => return Err("No input file specified"),
        };

        Ok(Config { input })
    }
}

fn main() {
    let config = Config::build(env::args()).unwrap_or_else(|err| {
        eprintln!("");
        process::exit(1);
    });
}
