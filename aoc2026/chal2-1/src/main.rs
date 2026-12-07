
const INPUT_PATH: &str = "src/input.txt";
const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn load_input(file_path: &str) -> Vec<char> {
    let fs = std::fs::read_to_string(file_path);
    fs.unwrap().chars().collect::<Vec<char>>()
}

fn compute_route_length(path: &Vec<char>) -> u32 {
    let mut last_waypoint: u8 = 0;
    let mut route_length: u32 = 0;
    for i in path {
        let mut searching: bool = true;
        let mut steps: u8 = 0;

        while searching == true {
            steps += 1;
            last_waypoint = (last_waypoint + 1) % 6;
            let waypoint = WAYPOINTS.get(last_waypoint as usize);
            match waypoint {
                Some(c) => {
                    if i.eq_ignore_ascii_case(c) {
                        searching = false;
                    }
                },
                None => panic!("last_waypoint reached outside available WAYPOINTS!!")
            }
        }

        route_length += steps as u32;
    }

    route_length
}

fn main() {
    let path = load_input(INPUT_PATH);

    let route_length = compute_route_length(&path);

    println!("Total route length in {} waypoints was {} steps", path.len(), route_length);
}

#[cfg(test)]
mod tests {
    use super::compute_route_length;


    #[test]
    fn test_1() {
        let path = vec!['r','o','y','g','b','v'];

        assert_eq!(compute_route_length(&path), 11);
    }

    #[test]
    fn test_2() {
        let path = vec!['o', 'b'];

        assert_eq!(compute_route_length(&path), 4);
    }

    #[test]
    fn test_3() {
        let path = vec!['r'];

        assert_eq!(compute_route_length(&path), 6);
    }

    #[test]
    fn test_4() {
        let path = vec!['v','b','g','y','o','r'];

        assert_eq!(compute_route_length(&path), 30);
    }

    #[test]
    fn test_5() {
        let path = vec!['v','v','v','v','v','v'];

        assert_eq!(compute_route_length(&path), 35);
    }
}