use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::collections::{HashMap};
use std::cmp::Reverse;

fn read_ids() -> io::Result<Vec<i32>> {
    let file = File::open("ids.txt")?;
    let reader = BufReader::new(file);

    let mut ids: Vec<i32> = Vec::<i32>::new();

    for line in reader.lines() {
        let id: i32 = line?.parse().unwrap();
        ids.push(id);
    }

    Ok(ids)
}

fn get_counts(ids: &[i32]) -> io::Result<HashMap<i32, i32>> {
    let mut counts = HashMap::new();

    for &id in ids {
        let count = counts.get(&id).copied().unwrap_or(0);
        counts.insert(id, count + 1);
    }

    Ok(counts)
}

fn print_top_three(pairs: &mut [(i32, i32)]) -> io::Result<()> {
    pairs.sort_by_key(|&(_, v)| Reverse(v));

    let top_three: Vec<i32> = pairs
        .iter()
        .take(3)
        .map(|(id, _)| *id)
        .collect();

    let multiplied: i32 = top_three.iter().product();

    println!("Top 3 IDs: {:?}", top_three);
    println!("Multiplied Together: {:?}", multiplied);

    Ok(())
}


fn main() -> io::Result<()> {
    let raw_ids = read_ids()?;
    let counts_map = get_counts(&raw_ids)?;

    let mut pairs: Vec<(i32, i32)> = counts_map.into_iter().collect();
    print_top_three(&mut pairs)?;

    Ok(())
}
