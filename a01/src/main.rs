use std::{collections::HashMap, fs};

fn main() {
    let mut freq: HashMap<i32, i32> = HashMap::new();
    fs::read_to_string("input")
        .expect("Failed to read input")
        .split("\n")
        .for_each(|line| {
            if line.is_empty() {
                return;
            }

            let key: i32 = line.trim().parse().expect("not a number");
            match freq.get_mut(&key) {
                Some(val) => {
                    *val += 1;
                }
                None => {
                    freq.insert(key, 0);
                }
            };
        });

    let mut hash: Vec<(i32, i32)> = freq.into_iter().collect();
    hash.sort_by_key(|kv| kv.1);

    let answer_1: i32 = hash.iter().skip(hash.len() - 3).map(|kv| kv.0).product();
    let answer_2: i32 = hash.iter().take(3).map(|kv| kv.0).product();

    println!("Day 1: {} {}", answer_1, answer_2);
}
