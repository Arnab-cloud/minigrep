use std::{
    error::Error,
    fs::File,
    io::{BufRead, BufReader},
    vec::Vec,
};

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

pub struct Findings {
    query: String,
    data: Vec<(u32, Vec<usize>, String)>,
}

impl Findings {
    pub fn print(&self) {
        let query_len = self.query.len();
        let mut prev_idx = 0;
        let mut formated_output = String::new();

        self.data.iter().for_each(|(line_num, idxs, line)| {
            formated_output.push_str(&fmt_cyan!("{}", line_num));
            formated_output.push(':');

            for idx in idxs {
                formated_output.push_str(&line[prev_idx..*idx]);
                formated_output.push_str(&fmt_red!("{}", &line[*idx..*idx + query_len]));
                prev_idx = *idx + query_len;
            }

            formated_output.push_str(&line[prev_idx..]);
            prev_idx = 0;
        });

        print!("{}", formated_output);
    }

    pub fn results(&self) -> Vec<&str> {
        self.data.iter().map(|rec| rec.2.as_str()).collect()
    }
}

pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    contents
        .split('\n')
        .filter(|line| line.contains(query))
        .collect()
}

pub fn search_case_insensitive<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    contents
        .split('\n')
        .filter(|line| line.to_lowercase().contains(&query.to_lowercase()))
        .collect()
}

pub fn search_for_query(query: &str, file_path: &str) -> Result<Findings, Box<dyn Error>> {
    let file = File::open(file_path)?;

    let mut matches: Vec<(u32, Vec<usize>, String)> = Vec::new();

    let mut buf = String::new();
    let mut buf_reader = BufReader::new(file);
    let mut line_num: u32 = 1;
    while 0 != buf_reader.read_line(&mut buf)? {
        let mut idx = 0;
        let mut arr: Vec<usize> = Vec::new();

        while let Some(i) = buf[idx..].find(query) {
            arr.push(idx + i);
            idx += i + query.len();
        }

        if arr.len() > 0 {
            matches.push((line_num, arr, buf.clone()));
        }
        line_num += 1;
        buf.clear();
    }

    Ok(Findings {
        data: matches,
        query: String::from(query),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_result() {
        let query = "duct";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.";
        assert_eq!(vec!["safe, fast, productive."], search(query, contents));
    }

    #[test]
    fn case_sensitive() {
        let query = "duct";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.
Duct tape.";

        assert_eq!(vec!["safe, fast, productive."], search(query, contents));
    }

    #[test]
    fn case_insensitive() {
        let query = "rUsT";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.
Trust me.";

        assert_eq!(
            vec!["Rust:", "Trust me."],
            search_case_insensitive(query, contents)
        );
    }
}
