use std::{env, fs::File, io::{BufRead, BufReader, Error}, result};

type Result<E> = result::Result<(),E>;

struct Findings {
    data: Vec<(u32, usize, String)>
}

impl Findings {
    fn print(&self) {
        self.data.iter().for_each(|x| {
            print!("{}: {}", x.0, x.2)
        });
    }
}

fn search_for_query(filename: &str, query: &str) -> result::Result<Findings, Error>{
    let file = File::open(filename)?;

    let mut matches : Vec<(u32, usize, String)> = Vec::new();

    let mut buf = String::new();
    let mut buf_reader = BufReader::new(file);
    let mut line_num: u32 = 1;
    while 0 != buf_reader.read_line(&mut buf)? {
        match buf.find(query) {
            Some(idx) => matches.push((line_num, idx, buf.clone())),
            None => {}
        }
        line_num += 1;
        buf.clear();
    }

    Ok(Findings{data: matches})
}

fn main() -> Result<()>{
    let args: Vec<String> = env::args().collect();

    if 3 > args.len() {
        eprintln!("Atleast two values are required");
    }

    let query = &args[1];
    let filename = &args[2];

    search_for_query(filename, query).map_err(|err| {
        eprintln!("ERROR: {err}")
    })?.print();

    Ok(())
}
