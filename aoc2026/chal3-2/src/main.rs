

const INPUT_FILE: &str = "src/input.txt";
const TREE_CHAR: char = '#';


fn load_input(file_path: &str) -> Vec<Vec<char>> {
    let fs = std::fs::read_to_string(file_path);
    fs.unwrap().split('\n').map(|ss| ss.chars().collect::<Vec<char>>()).collect::<Vec<Vec<char>>>()
}



fn main() {
    let input = load_input(INPUT_FILE);

    let mut tree_groups = 0;

    let rows = input.len();
    for size in 2..=rows {
        for rotation in 0..=(rows - size) {
            for i in 0..rows { // rows
                if (i + size - 1 + rotation) >= rows {
                    break; // We are too far down, with the search area, stop.
                }
                let cols = input[i].len();
                for j in 0..cols {
                    if (j + size - 1 + rotation) >= cols {
                        break; // too wide of a search area, jump to next row
                    }
                    let lt_char = input[i][j + rotation];
                    let rt_char = input[i + rotation][j + size - 1 + rotation];
                    let lb_char = input[i + size - 1][j];
                    let rb_char = input[i + size - 1 + rotation][j + size - 1];
                    if lt_char == TREE_CHAR && rt_char == TREE_CHAR && lb_char == TREE_CHAR && rb_char == TREE_CHAR {
                        tree_groups += 1;
                    }
                }
            }
        }
    }

    println!("Found {} any-rotated tree groups in a {}x{} grid", tree_groups, rows, rows)
}
