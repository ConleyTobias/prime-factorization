# Prime Factorizer (Rust)

A simple Rust program that takes a number as input and breaks it down into its prime factors.

It uses simple division and a cache (for speed).

## What it does

Given a positive integer, the program will:

- Find its prime factors
- Count how many times each factor appears
- Print the result in exponent form

## Example:

Input: 72

Output: 2^3, 3^2

## How it works

The program:

1. Takes in user input
2. Iterates through all numbers up to the sqrt of the input
3. Checks if each number is a prime via a cached prime list
4. Divide until the number contains no more of that factor
5. Stores results in a hash map as `prime → exponent`
6. Prints the final factorization

## Running the program

Make sure you have Rust installed, then run:

```bash
cargo run