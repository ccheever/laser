unsafe extern "C" {
    fn laser_select_rule(index: u32, x: u32, result: *mut u32) -> u32;
}

fn main() {
    let choices: [&dyn Fn(u32) -> u32; 2] = [&|x| x * 2, &|x| x * x];
    for (index, op) in choices.iter().enumerate() {
        for x in [0, 1, 3, 65535] {
            let mut answer = 0;
            let status = unsafe { laser_select_rule(index as u32, x, &mut answer) };
            assert_eq!(status, 0);
            assert_eq!(answer, op(x));
        }
    }
}
