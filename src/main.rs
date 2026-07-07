use std::collections::HashMap;
use std::io;
use std::time::Instant;

fn main() {
    let input = read_input();
    let start = Instant::now();
    print_factors(&factor(input));
    println!("Elapsed time: {:.2?}", start.elapsed());
}

fn read_input() -> u64 {
    let mut input = String::new();
    eprint!("Enter a number: ");

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");

    match input.trim().parse::<u64>() {
        Ok(n) => n,
        Err(_) => {
            eprintln!("Please type a valid positive integer!");
            std::process::exit(1);
        }
    }
}

fn factor(mut input: u64) -> HashMap<u64, u64> {
    let mut factors: HashMap<u64, u64> = HashMap::new();
    let mut primes: Vec<u64> = Vec::new();

    let mut num = 2;

    while num * num <= input {
        if is_prime(num, &primes) {
            primes.push(num);

            while input % num == 0 {
                *factors.entry(num).or_insert(0) += 1;
                input /= num;
            }
        }

        num += 1;
    }

    if input > 1 {
        *factors.entry(input).or_insert(0) += 1;
    }

    factors
}

fn is_prime(n: u64, primes: &[u64]) -> bool {
    for p in primes {
        if p * p > n {
            break;
        }
        if n % p == 0 {
            return false;
        }
    }
    true
}

fn print_factors(factors: &HashMap<u64, u64>) {
    for (p, c) in factors {
        eprintln!("{}^{}", p, c);
    }
}