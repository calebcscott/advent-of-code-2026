use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};


const DATA_PATH: &str = "data/input.txt";

// probably don't need functions for these, but love me some funciton pointers
fn get_max_key(count_to_crate_number: &HashMap<i32, Vec<i32>>) -> (i32, Vec<i32>) {
    let (count, crate_numbers) = count_to_crate_number.into_iter().max_by_key(|&(k, _)| k).expect("No valid entry");
    (*count, crate_numbers.clone())
}

fn get_min_key(count_to_crate_number: &HashMap<i32, Vec<i32>>) -> (i32, Vec<i32>) {
    let (count, crate_numbers) = count_to_crate_number.into_iter().min_by_key(|&(k, _)| k).expect("No valid entry");
    (*count, crate_numbers.clone())
}


fn get_product<F>(occurances: &HashMap<i32, i32>, key_fn: F) -> i32 
where F: Fn(&HashMap<i32, Vec<i32>>) -> (i32, Vec<i32>)
{
    let mut inverted: HashMap<i32, Vec<i32>> = HashMap::new();
    // Inverting to get count as index to collect create ids/nubmers as vectors
    for (crate_number, count) in occurances {
        inverted.entry(*count).or_default().push(*crate_number);
    }
    let mut crates: Vec<i32> = Vec::new(); 
    // Use key_fn to get the "current" max/min key/occurrance/count and then remove to get next
    // iterate until max size is met
    while crates.len() < 3 {
        let (count, mut crate_numbers) = key_fn(&inverted);
        crates.append(&mut crate_numbers);
        inverted.remove(&count);
    }
    let product = crates.iter().copied().reduce(|a, b| a*b).expect("Invalid crates");
    product
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let file = File::open(DATA_PATH)?;
    let reader = BufReader::new(file);

    let mut occurances: HashMap<i32, i32> = HashMap::new();
    for line_result in reader.lines() {
        let line =  line_result?;
        let crate_number: i32 = line.trim().parse()?;
        let count = occurances.entry(crate_number).or_insert(0);
        *count += 1;
    }
    let max_product = get_product(&occurances, get_max_key);
    println!("Max product: {}", max_product);
    let min_product = get_product(&occurances, get_min_key);
    println!("Min product: {}", min_product);

    Ok(())
}
