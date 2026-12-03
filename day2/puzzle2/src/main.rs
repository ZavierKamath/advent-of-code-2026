use std::fs::File;
use std::io::{self, BufRead, BufReader};
use indexmap::IndexMap;
use std::collections::HashMap;

const ROYGBV: &str = "roygbv";
const RVBGYO: &str = "rvbgyo";

fn get_raw_prog() -> io::Result<String> {
    let file = File::open("program.txt")?;
    let reader = BufReader::new(file);

    let mut pattern = String::from("");

    for line in reader.lines() {
        pattern = line?;
    }

    if pattern.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData, "No pattern found"
        ));
    }

    Ok(pattern)
}

fn get_opt_prog(raw_prog: &str) -> io::Result<String> {
   let mut opt_prog = String::new();

   let mut char_counts: IndexMap<char, usize> = IndexMap::new();
   // Furthest distance from r doesnt follow ROYGBV order
   // It follows RVBGYO
   for c in RVBGYO.chars() {
       char_counts.insert(c, 0);
   }

   for c in raw_prog.chars() {
       *char_counts.entry(c).or_insert(0) += 1;
   }

   for (c, count) in char_counts.iter_mut() {
       opt_prog.push_str(&c.to_string().repeat(*count));
   }

   Ok(opt_prog)
}

fn get_dists(prog: &str) -> io::Result<Vec<i32>> {
    let mut dists = Vec::<i32>::new();

    let mut color_map = HashMap::new();

    for (count, c) in ROYGBV.chars().enumerate() {
        color_map.insert(c, count);
    }

    let mut cur = 'r';
    let mut pos: i32;

    for next in prog.chars() {
        let target = color_map.get(&next).copied().unwrap() as i32;
        pos = color_map.get(&cur).copied().unwrap() as i32;

        let mut dist = (6 - pos + target) % 6;
        // Can't have 0 distance, same to same is 6
        if dist == 0 { dist = 6 }
        dists.push(dist);

        cur = next;
    }

    Ok(dists)
}

fn print_tot_dist(dists: &[i32]) -> io::Result<()> {
    let tot: i32 = dists.iter().sum();
    println!("Summed distances: {tot}");
    Ok(())
}

fn main() -> io::Result<()> {
    let raw_prog = get_raw_prog()?;
    let opt_prog = get_opt_prog(&raw_prog)?;
    let dists = get_dists(&opt_prog)?;
    print_tot_dist(&dists)?;
    Ok(())
}
