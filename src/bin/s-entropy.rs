use std::fs;
use std::env;
use std::collections::HashMap;

fn main() {
    let args: Vec<String> = env::args().collect();
    println!("{:?}", args);
    let filename = &args[1];

    let contents = fs::read(filename)
        .expect("Something went wrong reading the file");
    let mut byte_freq = HashMap::new();

    for byt in contents {
        let counter = byte_freq.entry(byt).or_insert(0);
        *counter += 1;
    }

    let total: i32 = byte_freq.values().sum();

    let s_entropy: f64 = byte_freq.values().map(|occur| {
        let p = f64::from(*occur) / f64::from(total);
        p * p.log2()
    }).sum();
    
    println!("Entropy {}", -s_entropy);
}
