use std::collections::VecDeque;
use std::fs;
// use std::thread;
// use std::time::Duration;

#[derive(Debug)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

const FILE_PATH: &str = "real_input.txt";

fn main() {
    let program: String = fs::read_to_string(FILE_PATH).expect("Could not read the file");

    // We always start at red, so the second step is always orange
    let mut queue: VecDeque<Waypoint> = VecDeque::from([
        Waypoint::Orange,
        Waypoint::Yellow,
        Waypoint::Green,
        Waypoint::Blue,
        Waypoint::Violet,
        Waypoint::Red,
    ]);
    let mut distance: i32 = 0;
    for step in program.chars() {
        let mut walking: bool = true;
        while walking {
            let waypoint = queue.pop_front().expect("Queue should always be populated.");
            // println!("step is: {step}");
            // println!("tmp is {:?}", waypoint);
            //thread::sleep(Duration::from_millis(10));
            distance += 1;
            if step == get_char(&waypoint) {
                walking = false;
            }
            queue.push_back(waypoint);
        }
        // print!("\nnext step\n------------------------------------------------\n");
    }

    println!("Total distance traveled is {distance}");
}

// fn get_waypoint(c: char) -> Option<Waypoint> {
//     return match c {
//         'r' => Some(Waypoint::Red),
//         'o' => Some(Waypoint::Orange),
//         'y' => Some(Waypoint::Yellow),
//         'g' => Some(Waypoint::Green),
//         'b' => Some(Waypoint::Blue),
//         'v' => Some(Waypoint::Violet),
//         _   => None,
//     }
// }

fn get_char(waypoint: &Waypoint) -> char {
    match waypoint {
        Waypoint::Red => 'r',
        Waypoint::Orange => 'o',
        Waypoint::Yellow => 'y',
        Waypoint::Green => 'g',
        Waypoint::Blue => 'b',
        Waypoint::Violet => 'v',
    }
}
