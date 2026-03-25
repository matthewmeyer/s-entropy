use std::fs;
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    println!("{:?}", args);
    let filename = &args[1];

    let contents = fs::read(filename)
        .expect("Something went wrong reading the file");
    let mut byte_freq: [i32; 256] = [0; 256];

    for byt in contents {
        byte_freq[byt as usize] = byte_freq[byt as usize] + 1;
    }

    println!("Entropy {:#?}", byte_freq);
}
