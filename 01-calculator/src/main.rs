use std::io;

fn main() {
    let mut input1 = String::new();
    let mut input2 = String::new();

    let mut option = String::new();

    io::stdin().read_line(&mut option).expect("Failed to read operator");

    let option: char = option.trim().parse().expect("Invalid operator entered");

    io::stdin()
        .read_line(&mut input1)
        .expect("Failed read a line");

    let input1: f64 = input1
        .trim()
        .parse()
        .expect("Not a valid number");

    io::stdin()
        .read_line(&mut input2)
        .expect("Failed read a line");

    let input2: f64 = input2
        .trim()
        .parse()
        .expect("Not a valid number");

    let result = match option {
        '+' => input1 + input2,
        '-' => input1 - input2,
        '/' => input1 / input2,
        '*' => input1 * input2,
        _ => {
            println!("Unkown operator!");
            0.0
        }
    };

    println!("{}", result);
}