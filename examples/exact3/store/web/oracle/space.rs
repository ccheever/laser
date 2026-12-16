#![allow(unexpected_cfgs, dead_code, unused_imports)]
#![deny(unsafe_code)]
include!(env!("SW_QUOTA"));
fn main() {
    println!("{}", include_str!("space_tests.lsrk"));
    println!("{}", include_str!("extent_tests.lsrk"));
    println!("{}", include_str!("worker_tests.lsrk"));
    println!("{}", include_str!("holder_tests.lsrk"));
    println!("{}", include_str!("reserve_tests.lsrk"));
    println!("{}", include_str!("maintenance_tests.lsrk"));
    println!("{}", include_str!("rewrite_tests.lsrk"));
    println!("{}", include_str!("seal_tests.lsrk"));
    println!("{}", include_str!("turn_tests.lsrk"));
    println!("{}", include_str!("fill_tests.lsrk"));
    println!("{}", include_str!("query_tests.lsrk"));
    println!("{}", include_str!("range_tests.lsrk"));
    println!("{}", include_str!("read_tests.lsrk"));
    println!("{}", include_str!("lease_tests.lsrk"));
    println!("{}", include_str!("pin_tests.lsrk"));
    println!("{}", include_str!("block_tests.lsrk"));
    println!("{}", include_str!("value_tests.lsrk"));
    println!("{}", include_str!("list_tests.lsrk"));
    println!("{}", include_str!("levels_tests.lsrk"));
    println!("{}", include_str!("job_tests.lsrk"));
    println!("{}", include_str!("clean_tests.lsrk"));
    println!("{}", include_str!("directory_tests.lsrk"));
    println!("{}", include_str!("valuing_helpers.lsrk"));
    println!("{}", include_str!("walking_tests.lsrk"));
    println!("{}", include_str!("valuing_tests.lsrk"));
    println!("{}", include_str!("transfer_tests.lsrk"));
    space::vectors();
    meter::cases();
}
