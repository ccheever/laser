use exact_kernel_style::svg::TransformOrigin;
use std::{hint::black_box,time::Instant};

const INPUTS: [&str; 7] = [
    "center", "top left", "37.5% 12px", "1em", "bottom 3%", "0 0 1px", "right bottom 0px"
];

fn evaluate(text: &str) -> Option<String> {
    TransformOrigin::parse(text).map(|value|value.css())
}
