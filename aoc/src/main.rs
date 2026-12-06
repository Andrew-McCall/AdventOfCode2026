use std::{fmt::Display, time::Instant};

fn main() {
    let ran = false;

    if !ran {
        println!("No day(s) selected.");
    }
}

#[allow(dead_code)]
fn execute<T: Display>(action: impl Fn() -> T) -> bool {
    let start = Instant::now();
    let result = action();
    let duration = start.elapsed();

    println!("Answer: {result}");
    println!("Time elapsed: {:.8} seconds\n", duration.as_secs_f64());
    true
}
