use std::collections::{HashMap, hash_map::Entry::{Occupied, Vacant}};

const INPUT_FILE: &str = "src/input.txt";

struct ID(u16);

struct Pair(ID, u8);

fn load_input(file_path: &str) -> Vec<ID> {
    let fs = std::fs::read_to_string(file_path).expect("Failed to read input file");
    fs.lines().map(|line| ID(line.parse().expect("Failed to parse ID"))).collect()
}

fn main() {
    let input: Vec<ID> = load_input(INPUT_FILE);
    let mut id_map: HashMap<u16, u8> = HashMap::new();

    for id in &input {
        let entry = id_map.entry(id.0);
        match entry {
            Occupied(mut e) => {
                e.insert(*e.get()+1);
            },
            Vacant(e) => {
                e.insert(1);
            }
        }
    }

    let mut common_ids: [Option<Pair>; 3] = [const { None }; 3];

    for common_id in &mut common_ids {
        let mut best_key: Option<Pair> = None;

        for (_key, _val) in id_map.iter() {
            match &best_key {
                Some(p) => {
                    if p.1 < *_val { continue; }
                    best_key = Some(Pair(ID(*_key), *_val))
                },
                None => {
                    best_key = Some(Pair(ID(*_key), *_val));
                }
            }
        }
        
        *common_id = best_key;

        if let Some(p) = common_id {
            id_map.remove(&p.0.0);
        } else {
            unreachable!()
        }
    }

    let ids = common_ids.iter().flatten().map(|opt| opt).collect::<Vec<_>>();

    println!("Found the 3 least common ids to be: {}", ids.iter().map(|p| format!("({}, {})", p.0.0, p.1)).collect::<Vec<_>>().join(", "));

    let res = ids.iter().fold(1u64, |acc, p| acc * (p.0.0 as u64));

    println!("The product of the 3 least common ids is: {}", res);
    
}
