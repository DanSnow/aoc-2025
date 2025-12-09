use rootcause::prelude::*;
use std::io::{self, BufRead, BufReader};

#[derive(Debug, Clone, Copy)]
struct SpinLock {
    current: i32,
    password: i32,
}

impl SpinLock {
    fn new() -> Self {
        Self {
            current: 50,
            password: 0,
        }
    }
    fn right(&mut self, tick: i32) {
        self.current += tick;
        self.current %= 100;
        if self.current == 0 {
            self.password += 1;
        }
    }

    fn left(&mut self, tick: i32) {
        self.current -= tick;
        while self.current < 0 {
            self.current += 100;
        }
        if self.current == 0 {
            self.password += 1;
        }
    }
}

fn main() -> Result<(), Report> {
    let stdin = io::stdin().lock();
    let stdin = BufReader::new(stdin);
    let mut spinlock = SpinLock::new();

    for line in stdin.lines() {
        let line = line.context("Fail to read line")?;
        let line = line.trim();
        match line.as_bytes() {
            [b'L', ..] => {
                let n = line[1..].parse::<i32>().context("Fail to parse left")?;
                spinlock.left(n);
            }
            [b'R', ..] => {
                let n = line[1..].parse::<i32>().context("Fail to parse right")?;
                spinlock.right(n);
            }
            _ => (),
        }
    }

    println!("{:?}", spinlock);
    Ok(())
}
