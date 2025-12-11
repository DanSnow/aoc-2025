use rootcause::prelude::*;
use std::io::{self, BufRead, BufReader};

fn main() -> Result<(), Report> {
    let stdin = io::stdin();
    let stdin = stdin.lock();
    let stdin = BufReader::new(stdin);
    let mut ans = 0;

    for line in stdin.lines() {
        let line = line?;
        let line = line.trim();

        let (left, pos) = find_max(line);
        if pos == line.len() - 1 {
            let (left, pos) = find_max(&line[0..pos]);
            let (right, _) = find_max(&line[(pos + 1)..]);
            ans += left * 10 + right;
        } else {
            let (right, _) = find_max(&line[(pos + 1)..]);
            ans += left * 10 + right;
        }
    }
    println!("{ans}");
    Ok(())
}

fn find_max(s: &str) -> (u32, usize) {
    let mut max = 0;
    let mut pos = 0;
    for (index, c) in s.chars().enumerate() {
        let digit = c.to_digit(10).expect("not digit");
        if digit > max {
            max = digit;
            pos = index;
        }
        // it's already maximum
        if max == 9 {
            break;
        }
    }
    (max, pos)
}
