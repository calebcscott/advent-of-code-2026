
use std::fs;
use std::collections::HashMap;


const DATA_PATH: &'static str = "data/input.txt";


fn get_distance_from_sequence(seq: &Vec<char>) -> i32 {
    // todo move to static, const, or simple match?
    let char_index = HashMap::from([
        ('r', 0),
        ('o', 1),
        ('y', 2),
        ('g', 3),
        ('b', 4),
        ('v', 5),
    ]);
    seq
        .iter()
        .filter_map(|c| char_index.get(c).copied())
        .scan(None, |prev, curr| {
            let pos = match *prev {
                Some(p) => p,
                None => 0,
            };
            let d = (curr + (6 - pos)) % 6;
            let distance = if d == 0 { 6 } else { d };
            *prev = Some(curr);
            Some(distance)
        })
        .sum()
}

/*
* distance = (i + (max - p))% 6 
*
* {
*   d == 0, d = 6
*   d > 0, d = d
* }
*
*/
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let content = fs::read_to_string(DATA_PATH)?;
    let chars: Vec<char> = content.trim().chars().collect();
    let total_distance: i32 = get_distance_from_sequence(&chars);
    println!("Total distance of sequence: {}", total_distance);

    // reordered index for max distance
    // max distance from r
    // r, v, b, g, y, o
    let custom_order = vec!['r', 'v', 'b', 'g', 'y', 'o'];
    let mut new_order = chars;
    new_order.sort_by_key(|c| {

        custom_order.iter()
            .position(|&x| x == *c)
            .unwrap_or(usize::MAX)
    });
    let max_distance = get_distance_from_sequence(&new_order);
    println!("Max distance of sequence: {}", max_distance);


    Ok(())
}
