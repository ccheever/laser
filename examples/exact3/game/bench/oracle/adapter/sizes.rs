#[allow(unused,non_snake_case)]
mod k { include!(env!("LANE_ABI")); }

fn main() {
    println!("[{}, {}]", k::gb_size(0).unwrap(), k::gb_size(1).unwrap());
}
