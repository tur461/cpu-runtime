use cpu_runtime::main;
use rayon::prelude::*;

#[main]
fn main() {
    // Compute the sum of squares of numbers from 1 to 1_000_000 in parallel.
    let sum_of_squares: u64 = (1..=1_000_000u64).into_par_iter().map(|x| x * x).sum();

    println!("Sum of squares: {}", sum_of_squares);

    // Find the maximum value in parallel using reduce.
    let max = (1..=1_000_000u64)
        .into_par_iter()
        .reduce(|| 0, |a, b| a.max(b));

    println!("Maximum: {}", max);
}
