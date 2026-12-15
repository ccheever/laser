include!("origins.rs");

fn main() {
    for origin in ORIGINS {
        println!("origin {} {}", origin as u32, origin.allows_interactive_auth());
    }
}
