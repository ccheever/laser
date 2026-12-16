use exact_apple_tool::launch::*;
use serde_json::json;

fn main() {
    let order = schedule();
    for index in (0..=order.len()).chain([u32::MAX as usize]) {
        let answer = order.get(index).map(|(r,a)| 2 * *r as u32 + *a as u32).unwrap_or(u32::MAX);
        println!("{}", json!(["schedule",index,answer]));
    }
}
