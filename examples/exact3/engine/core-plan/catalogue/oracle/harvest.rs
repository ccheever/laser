#![allow(dead_code, unused_imports)]
use exact_core_plan::StyleColumn;
#[path = "src/catalog.rs"]
mod catalog;

fn main() {
    // src/tests.rs::the_uikit_viewport_follows_the_presenter_even_with_shared_web_metrics
    use catalog::AdmissionHost::*;
    use StyleColumn::*;
    for host in [Portable, UIKit, AppKit, AndroidCanvas] {
        for column in [Some(Web), Some(Ios), Some(Mac), Some(Neutral), Some(Material), Some(Terminal), None] {
            println!("viewport\t{}\t{}\t{}", host as u32, column.map_or(u32::MAX, |c| c as u32),
                     host.uikit_viewport(column));
        }
    }
}
