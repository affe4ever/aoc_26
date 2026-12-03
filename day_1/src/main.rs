use std::collections::HashMap;
// there is std::collections::BTreeMap sort by key
// probably could've been used instead
use std::fs;

const FILE_PATH: &str = "real_input.txt";

fn main() {
    println!("In file {FILE_PATH}");

    let contents: String = fs::read_to_string(FILE_PATH).expect("Could not read the file");

    let mut count_id: HashMap<i32, i32> = HashMap::new();

    for id in contents.split('\n') {
        let id_as_int: i32 = id.parse().unwrap();
        let val: Option<&i32> = count_id.get(&id_as_int);
        match val {
            None => count_id.insert(id_as_int, 1),
            _ => count_id.insert(id_as_int, val.unwrap() + 1),
        };
    }

    let mut largest_3: [(i32, i32); 3] = [(0, 0), (0, 0), (0, 0)];
    let mut smallest_3: [(i32, i32); 3] = [(0, 0), (0, 0), (0, 0)];
    let mut i = 0;
    for (id, count) in &count_id {
        if i < 3 {
            largest_3[i] = (*id, *count);
            smallest_3[i] = (*id, *count);
            i += 1;
        } else {
            let mut smallest_large = 0;
            let mut largest_small = 0;
            for j in 0..3 {
                if largest_3[smallest_large].1 > largest_3[j].1 {
                    smallest_large = j;
                }
                if smallest_3[largest_small].1 < smallest_3[j].1 {
                    largest_small = j;
                }
            }
            if *count > largest_3[smallest_large].1 {
                largest_3[smallest_large] = (*id, *count);
            } else if *count < smallest_3[largest_small].1 {
                smallest_3[largest_small] = (*id, *count);
            }
        }
    }

    let mut max_val: i32 = 1;
    for (id, _count) in largest_3 {
        max_val *= id;
    }
    print!("The most appearing ids: {:?}\n", largest_3);
    print!("\tMultiplied: {}\n", max_val);

    let mut min_val = 1;
    for (id, _count) in smallest_3 {
        min_val *= id;
    }
    print!("The least appearing ids: {:?}\n", smallest_3);
    print!("\tMultiplied: {}\n", min_val);
}
