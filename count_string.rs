fn main() {
    let length = count_string("Hello, world!");
    println!("The length of the string is: {length}");
}

fn count_string(string: &str) -> usize {
    string.len()
}