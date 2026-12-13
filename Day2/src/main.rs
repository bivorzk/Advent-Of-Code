fn color_value(color: char) -> usize {
    match color {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Unknown color: {color}"),
    }
}

fn main() {
    println!("Hello, world!");

 let pattern = std::fs::read_to_string("input.txt").expect("Failed to read input file").trim().to_string();
//    println!("Content: {}", content);
 //   let content = "roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv";

    let content = "roygbv";
    let mut remaining = [0usize; 6];
    for color in pattern.chars() {
        remaining[color_value(color)] += 1;
    }

    let colors: Vec<usize> = content.chars().map(color_value).collect();
    let mut position = 0usize;
    let mut distance = 0usize;
    let mut rearranged = String::new();

    while remaining.iter().any(|&count| count > 0) {
        let mut selected = None;
        let mut longest_distance = 0usize;

        for (color, &count) in remaining.iter().enumerate() {
            if count == 0 {
                continue;
            }

            let next_distance = (1..=colors.len())
                .find(|&steps| colors[(position + steps) % colors.len()] == color)
                .expect("A required color is not present in content");
            if next_distance > longest_distance {
                longest_distance = next_distance;
                selected = Some(color);
            }
        }

        let selected = selected.expect("no colours left to select");
        remaining[selected] -= 1;
        rearranged.push(content.chars().nth(selected).expect("Selected color is out of range"));
        distance += longest_distance;
        position = (position + longest_distance) % colors.len();
    }

    println!("Answer: {}", distance);
    println!("Rearranged: {}", rearranged);
    println!("Length of content: {}", content.len());

}
