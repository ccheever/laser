include!("private.rs");

fn main() {
    for flat in [false, true] {
        let value = retained(flat);
        println!("{}\t{}", u8::from(flat), value.escape_default());
    }
}
