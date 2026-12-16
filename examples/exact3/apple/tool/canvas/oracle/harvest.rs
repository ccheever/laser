include!("reference.rs");

fn vector(name: &str, input: &[u8], output: &[u8]) {
    let hex = |data: &[u8]| data.iter().map(|b| format!("{b:02x}")).collect::<String>();
    println!("{name}:{}:{}", hex(input), hex(output));
}

fn main() {
    vector("header", &[], build::header().as_bytes());
}
