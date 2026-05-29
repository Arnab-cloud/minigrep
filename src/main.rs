use std::{env, fs::File, io::{BufRead, BufReader, Error}, result};

macro_rules! fmt_red {
    ($($arg:tt)*) => {
        format!("\x1b[31m{}\x1b[0m", format!($($arg)*))
    };
}


macro_rules! fmt_cyan {
    ($($arg:tt)*) => {
        format!("\x1b[36m{}\x1b[0m", format!($($arg)*))
    };
}

type Result<E> = result::Result<(),E>;

struct Findings {
    query: String,
    data: Vec<(u32, Vec<usize>, String)>
}

impl Findings {
    fn print(&self) {
        let query_len = self.query.len();

        let mut formated_output = String::new();

        self.data.iter().for_each(|(line_num, idxs, line)| {

            formated_output.push_str(&fmt_cyan!("{}", line_num));
            formated_output.push(':');

            let mut prev_idx = 0;
            for idx in idxs {
                formated_output.push_str(&line[prev_idx..*idx]);
                formated_output.push_str(&fmt_red!("{}",&line[*idx..*idx+query_len]));
                prev_idx = *idx+query_len;
            }

            formated_output.push_str(&line[prev_idx..]);
        });

        print!("{}",formated_output);
    }
}

fn search_for_query(filename: &str, query: &str) -> result::Result<Findings, Error>{
    let file = File::open(filename)?;

    let mut matches : Vec<(u32, Vec<usize>, String)> = Vec::new();

    let mut buf = String::new();
    let mut buf_reader = BufReader::new(file);
    let mut line_num: u32 = 1;
    while 0 != buf_reader.read_line(&mut buf)? {
        let mut idx = 0;
        let mut arr: Vec<usize> = Vec::new();

        while let Some(i) = buf[idx..].find(query)  {
           arr.push(idx + i);
           idx += i + query.len();
        }

        if arr.len() > 0 {
            matches.push((line_num, arr, buf.clone()));
        }
        line_num += 1;
        buf.clear();
    }

    Ok(Findings{data: matches, query: String::from(query)})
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
