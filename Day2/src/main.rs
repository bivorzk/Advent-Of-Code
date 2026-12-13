fn main() {
    println!("Hello, world!");

 let pattern = std::fs::read_to_string("input.txt").expect("Failed to read input file").trim().to_string();
//    println!("Content: {}", content);
 //   let content = "roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv";

    let content = "roygbv";
    let mut arr_pattern: Vec<char> = Vec::new();
    let mut counter = 0;
    let mut start = false;
    for i in 0..pattern.len() {
        arr_pattern.push(pattern.chars().nth(i).unwrap());
    }
    if arr_pattern.first() == Some(&'r') {
        arr_pattern.insert(0, 'r');
    }
//    println!("{:?}", content.len());

    for ch in content.chars().cycle() {
        if ch == 'r' {
            start = true;
        }
        if start {
            counter += 1;
        }
        if arr_pattern.first() == Some(&ch) && start {
            arr_pattern.remove(0);
            if !arr_pattern.is_empty() {
            } else {
                break;
            } 
        }
    }

    println!("Answer: {}", counter - 1);
    println!("Length of content: {}", content.len());

}
