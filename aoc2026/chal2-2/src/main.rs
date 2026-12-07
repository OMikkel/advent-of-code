
const INPUT_PATH: &str = "src/input.txt";
const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn load_input(file_path: &str) -> Vec<char> {
    let fs = std::fs::read_to_string(file_path);
    fs.unwrap().chars().collect::<Vec<char>>()
}

fn get_waypoint_index(waypoint: char) -> u8 {
    let mut index: u8 = 0;
    for (i, c) in WAYPOINTS.iter().enumerate() {
        if waypoint.eq_ignore_ascii_case(c) {
            index = i as u8;
            break;
        }
    }

    index
}

fn compute_length_from_waypoint(start: u8, end: u8) -> u8 {
    let mut last_waypoint: u8 = start;
    let mut searching: bool = true;
    let mut steps: u8 = 0;

    let waypoint = WAYPOINTS.get(end as usize);
    if let Some(t) = waypoint {
        while searching == true {
            steps += 1;
            last_waypoint = (last_waypoint + 1) % 6;
            let waypoint = WAYPOINTS.get(last_waypoint as usize);
            match waypoint {
                Some(c) => {
                    if t.eq_ignore_ascii_case(c) {
                        searching = false;
                    }
                },
                None => panic!("last_waypoint reached outside available WAYPOINTS!!")
            }
        }
    }

    steps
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

fn reorder_path(path: &Vec<char>) -> Vec<char> {
    let mut longest_path: Vec<char> = path.clone();
    let mut current_waypoint: u8 = 0;

    for slot_index in 0..longest_path.len() {
        let mut best_element: Option<(usize, u8)> = None;

        for look_index in slot_index..longest_path.len() {
            let waypoint_end = get_waypoint_index(longest_path[look_index]);
            let distance = compute_length_from_waypoint(current_waypoint, waypoint_end);

            match best_element {
                None => best_element = Some((look_index, distance)),
                Some((_, best_dist)) => {
                    if distance > best_dist {
                        best_element = Some((look_index, distance));
                    }
                }
            }
        }

        if let Some((best_idx, _)) = best_element {
            longest_path.swap(slot_index, best_idx);
            current_waypoint = get_waypoint_index(longest_path[slot_index]);
        }
    }

    longest_path
}

fn main() {
    let path = load_input(INPUT_PATH);
    
    let longest_path = reorder_path(&path);

    let route_length = compute_route_length(&longest_path);

    println!("Longest route length in {} waypoints was {} steps", longest_path.len(), route_length);
}

#[cfg(test)]
mod tests {
    use crate::compute_length_from_waypoint;
    use super::compute_route_length;
    use super::reorder_path;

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
    
    #[test]
    fn test_6() {
        assert_eq!(compute_length_from_waypoint(0, 0), 6);
        assert_eq!(compute_length_from_waypoint(0, 1), 1);
        assert_eq!(compute_length_from_waypoint(0, 2), 2);
        assert_eq!(compute_length_from_waypoint(0, 3), 3);
        assert_eq!(compute_length_from_waypoint(0, 4), 4);
        assert_eq!(compute_length_from_waypoint(0, 5), 5);
    }

    #[test]
    fn test_7() {
        let path = vec!['r','y','b','r','y','b'];

        let longest_path = reorder_path(&path);

        println!("Longest path {:?}", longest_path);
    
        assert_eq!(compute_route_length(&longest_path), 32);
    }

    #[test]
    fn test_8() {
        let path = vec!['v','r','v','b','v','g'];

        let longest_path = reorder_path(&path);

        println!("Longest path {:?}", longest_path);
    
        assert_eq!(compute_route_length(&longest_path), 33);
    }

    #[test]
    fn test_9() {
        let path = vec!['g','r','o','o','v','y','y','o','y','o'];

        let longest_path = reorder_path(&path);

        println!("Longest path {:?}", longest_path);
    
        assert_eq!(compute_route_length(&longest_path), 55);
    }
}