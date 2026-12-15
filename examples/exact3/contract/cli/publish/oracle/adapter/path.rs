#[path="abi/publisher.rs"]
mod k;
fn main() {
    let mut b=[0;128];
    let n=k::cli_surface_newer_rust(&mut b).unwrap();
    std::fs::write("tree/contract/cli/src/publish_surface_path.txt",&b[..n as usize]).unwrap();
}
