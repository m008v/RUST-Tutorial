use std::io;

fn main() {
    println!("Please enter a string:");
    let mut name = String::new();

    io::stdin()
        .read_line(&mut name)
        .expect("Lỗi nhập liệu");
    
    let length = count_string(name.trim_end());
    println!("The length of the string is: {length}");
}

fn count_string(string: &str) -> usize {
    string.len()
}