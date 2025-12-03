use std::{
    env,
    fs::{File, OpenOptions},
    io::{self, BufRead, BufReader, LineWriter, Read, Write},
    process,
};

struct Config {
    pub input: String,
}

impl Config {
    pub fn build(mut args: impl Iterator<Item = String>) -> Result<Config, &'static str> {
        args.next();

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

    println!("{}", &config.input);

    let f = File::open(&config.input).unwrap();
    let o = File::create_new("output.txt").unwrap_or(
        OpenOptions::new()
            .create(true)
            .read(true)
            .write(true)
            .open("output.txt")
            .unwrap(),
    );

    let mut reader = BufReader::new(f);

    let mut out = LineWriter::new(o);

    let mut count = 1;

    for line in reader.lines() {
        let l = line.unwrap();
        out.write_all(format!("{} ", count).as_bytes()).unwrap();
        out.write_all(l.as_bytes()).unwrap();
        out.write_all(b"\n").unwrap();
        count += 1;
    }
}
