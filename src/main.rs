use minigrep::{search_case_insensitive, search_for_query};
use std::{env, error::Error, fs::File, io::Read, process};

fn main() {
    let args: Vec<String> = env::args().collect();

    let config = Config::build(&args).unwrap_or_else(|err| {
        eprintln!("ERROR: parsing args: {}", err);
        eprintln!("INTENDED USE: minigrep <query> <filepath>");
        process::exit(1);
    });

    println!("Searching for: {}", config.query);
    println!("In file: {}", config.file_path);
    println!();

    if let Err(err) = run(&config) {
        eprintln!("ERROR: {}", err);
        process::exit(1);
    }
}

struct Config {
    query: String,
    file_path: String,
    case_sensitivity: bool,
}

impl Config {
    fn build(args: &[String]) -> Result<Config, &str> {
        if args.len() < 3 {
            return Err("not enough arguments");
        }

        Ok(Config {
            query: args[1].clone(),
            file_path: args[2].clone(),
            case_sensitivity: !env::var("IGNORE_CASE").unwrap().eq("TRUE"),
        })
    }
}

fn run(config: &Config) -> Result<(), Box<dyn Error>> {
    if config.case_sensitivity {
        return Ok(search_for_query(&config.query, &config.file_path)?.print());
    }
    let mut contents = String::new();
    File::open(&config.file_path)?.read_to_string(&mut contents)?;
    search_case_insensitive(&config.query, &contents)
        .iter()
        .for_each(|line| println!("{}", line));
    Ok(())
}
