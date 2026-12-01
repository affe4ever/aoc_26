use std::fs;
use std::collections::HashMap;

const FILE_PATH: &str = "real_input.txt";

fn main() {
    println!("In file {FILE_PATH}");

    let contents: String = fs::read_to_string(FILE_PATH)
        .expect("Could not read the file");

    let mut count_id: HashMap<i32, i32>  = HashMap::new();

    for id in contents.split('\n') {
        let id_as_int: i32 = id.parse().unwrap();
        let val: Option<&i32> = count_id.get(&id_as_int);
        match val {
            None    => count_id.insert(id_as_int, 1),
            _       => count_id.insert(id_as_int, val.unwrap() + 1),
        };
    }

    let mut biggest_3: [(i32, i32); 3] = [(0, 0), (0, 0), (0, 0)];
    let mut i = 0;
    for (id, count) in &count_id {
        if i < 3 {
            biggest_3[i] = (*id, *count);
            i += 1;
        }
        else {
            let mut smallest = 0;
            for j in 0..3 {
                if biggest_3[smallest].1 > biggest_3[j].1 {
                    smallest = j;
                }
            }
            if *count > biggest_3[smallest].1 {
                biggest_3[smallest] = (*id, *count);
            }
        }
    }
    
    print!("{:?}\n", biggest_3);
    
    let mut val: i32 = 1;
    for (id, _count) in biggest_3 {
        val *= id;
    }

    print!("The final value is: {}\n", val);
}

