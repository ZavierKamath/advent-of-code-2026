use std::fs::File;
use std::io::{self, BufRead, BufReader};

struct TreeMap {
    map_string: String,
    width: usize,
    height: usize
}

struct Pattern {
    width: usize,
    height: usize
}

struct Coord {
    y: usize,
    x: usize
}

fn get_tree_map() -> io::Result<TreeMap> {
    let file = File::open("map.txt")?;
    let reader = BufReader::new(file);
    let mut lines = reader.lines();

    let first_line = lines.next().ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidData, "File read error")
    })??;
    let line_width = first_line.len();

    let mut map_string = first_line;
    for line in lines {
        map_string.push_str(&line?);
    }

    let height = map_string.len() / line_width;

    let tree_map = TreeMap {
        map_string,
        width: line_width,
        height
    };

    Ok(tree_map)
}

fn get_patterns(width: usize, height: usize)
    -> io::Result<Vec<Pattern>> {
    let mut patterns = Vec::<Pattern>::new();
    for row in 1..=height {
        for col in 1..=width {
            if row == col {
                let pattern = Pattern {width: col, height: row};
                patterns.push(pattern);
            }
        }
    }
    Ok(patterns)
}

fn is_hashtag(ch: u8) -> io::Result<bool> {
    let res = ch == b'#';
    Ok(res)
}

fn get_rotations(corners: &[usize], map_width: i32) -> io::Result<Vec<Vec<usize>>> {
    let mut rotations = Vec::<Vec<usize>>::new();
    // rotate everything clockwise by width - 2 times and save each config
    let width = corners[1] - corners[0];

    let cw_rot_mvmnts = [map_width, -1, 1, -map_width];
    let mut cur_corners = corners.to_vec();

    for _rot in 0..(width - 1) {
        let mut rotation = Vec::<usize>::new();

        for (i, mvmnt) in cw_rot_mvmnts.iter().enumerate() {
            let new_corner = (cur_corners[i] as i32 + mvmnt) as usize;
            rotation.push(new_corner);
            cur_corners[i] = new_corner;
        }

        rotations.push(rotation);
    };

    Ok(rotations)
}

fn get_config_match_count(
    tree_map: &TreeMap,
    start: &Coord,
    pattern: &Pattern
) -> io::Result<i32> {
    let mut result = 0;
    let mut configs = Vec::<Vec<usize>>::new();

    // need to find part of string that correspond to start
    // which is start.y * tree_map.width + start.x
    // then see if theres a hashtag there
    // then add pattern.width and check that
    // then add pattern.y * tree_map.width from top left and check that
    // then add pattern.y * tree_map.width from top right and check that
    let tl = start.y * tree_map.width + start.x;
    let tr = tl + pattern.width;
    let bl = tl + (pattern.height * tree_map.width);
    let br = bl + pattern.width;
    let spots = vec![tl, tr, bl, br];

    configs.push(spots.clone());
    if pattern.width > 1 {
        let rotations = get_rotations(&spots, tree_map.width as i32)?;
        configs.extend(rotations);
    }

    for config in configs {
        let mut matching = true;
        for corner in config {
            let ch = tree_map.map_string.as_bytes()[corner];
            if !is_hashtag(ch)? {
                matching = false;
            };
        };
        if matching { result += 1 }
    }

    Ok(result)
}

fn print_match_counts(tree_map: TreeMap, patterns: &[Pattern]) -> io::Result<()> {
    let mut match_count = 0;
    let map_w = tree_map.width;
    let map_h = tree_map.height;
    for row in 0..map_h {
        for col in 0..map_w {
            for pattern in patterns {
                let pat_w = pattern.width;
                let pat_h = pattern.height;
                if ((row + pat_h) >= map_h) ||
                    ((col + pat_w) >= map_w) {
                    continue
                }
                let start = Coord {y: row, x: col};
                let matches = get_config_match_count(&tree_map, &start, pattern)?;
                match_count += matches;
            }
        }
    }
    println!("Square Tree Configs: {match_count}");
    Ok(())
}

fn main() -> io::Result<()> {
    let tree_map = get_tree_map()?;
    let patterns = get_patterns(tree_map.width, tree_map.height)?;
    print_match_counts(tree_map, &patterns)?;
    
    Ok(())
}
