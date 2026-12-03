use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::collections::{HashMap};

fn get_program() -> io::Result<String> {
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

fn get_dists(program: &str) -> io::Result<Vec<i32>> {
    let mut dists = Vec::<i32>::new();

    let roygbv = "roygbv";
    let mut color_map = HashMap::new();

    for (count, c) in roygbv.chars().enumerate() {
        color_map.insert(c, count);
    }

    let mut cur = 'r';
    let mut pos: i32;

    for next in program.chars() {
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
    let program = get_program()?;
    let dists = get_dists(&program)?;
    print_tot_dist(&dists)?;
    Ok(())
}
