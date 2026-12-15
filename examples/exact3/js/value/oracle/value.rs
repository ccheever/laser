use exact_js_value::json::{Json, Number};
include!(concat!(env!("LANE_ROOT"), "/scratch/numbers.rs"));

fn main() {
    numbers_are_written_as_the_formatter_wrote_them();
    println!("60009 numbers");
}
