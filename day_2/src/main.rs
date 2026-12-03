use std::collections::VecDeque;
use std::fs;

#[derive(Debug, PartialEq, PartialOrd, Clone)] // standard Ord, top is smallest
enum Waypoint {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

const FILE_PATH: &str = "real_input.txt";

fn main() {
    let program: String = fs::read_to_string(FILE_PATH).expect("Could not read the file");
    println!("Using file: {FILE_PATH}");

    // We always start at red
    let mut queue: VecDeque<Waypoint> = VecDeque::from([
        Waypoint::Red,
        Waypoint::Orange,
        Waypoint::Yellow,
        Waypoint::Green,
        Waypoint::Blue,
        Waypoint::Violet,
    ]);

    // Sort program r -> o -> y -> g -> b -> v
    let mut count: VecDeque<(Waypoint, i32)> = VecDeque::from([
        (Waypoint::Red, 0),
        (Waypoint::Orange, 0),
        (Waypoint::Yellow, 0),
        (Waypoint::Green, 0),
        (Waypoint::Blue, 0),
        (Waypoint::Violet, 0),
    ]);

    for step in program.chars() {
        if let Some(waypoint) = get_waypoint(step) {
            update_count(&mut count, waypoint);
        }
    }

    let mut sorted_program: Vec<Waypoint> = Vec::new();
    while !count.is_empty() {
        let val = count.front().unwrap().1;
        if val == 0 {
            count.pop_front();
            continue;
        } else {
            let key = count.pop_front().unwrap().0;
            for _i in 0..val {
                sorted_program.push(key.clone());
            }
            while !count.is_empty() {
                let (key, val) = count.pop_back().unwrap();
                for _j in 0..val {
                    sorted_program.push(key.clone());
                }
            }
        }
    }

    let mut distance: i32 = 0;
    // Take firts step, so list start at Orange
    let waypoint = queue
        .pop_front()
        .expect("Queue should always be populated.");
    queue.push_back(waypoint);
    // start walking B')
    for step in sorted_program {
        let mut walking: bool = true;
        while walking {
            let waypoint = queue
                .pop_front()
                .expect("Queue should always be populated.");
            distance += 1;
            if step == waypoint {
                walking = false;
            }
            queue.push_back(waypoint);
        }
    }

    println!("The final distance is: {distance}");
}

fn get_waypoint(c: char) -> Option<Waypoint> {
    match c {
        'r' => Some(Waypoint::Red),
        'o' => Some(Waypoint::Orange),
        'y' => Some(Waypoint::Yellow),
        'g' => Some(Waypoint::Green),
        'b' => Some(Waypoint::Blue),
        'v' => Some(Waypoint::Violet),
        _ => None,
    }
}

fn update_count(count: &mut VecDeque<(Waypoint, i32)>, waypoint: Waypoint) {
    let (_key, value) = count.get_mut(waypoint as usize).unwrap();
    *value += 1;
}
