fn main() {
    let v=caltrain::host_inputs().viewport;
    println!("pub fn test_inputs() -> bool:\n\treturn cal_input(0)=={} and cal_input(1)=={} and cal_input(2)=={}",v.width,v.height,v.font);
}
