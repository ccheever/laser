include!("common.rs");
include!("inputs.rs");
#[path = "adapter/lib.rs"]
mod port;
fn main() {
    let text = "Mountain View → San José\nSan Francisco\n".repeat(8);
    measure(&text, 16., AxisOffer::Definite(117.), true, |r| {
        compare(
            "measure",
            20000,
            || caltrain::MonospacePlatform.measure(black_box(r)),
            || port::MonospacePlatform.measure(black_box(r)),
        );
    })
}
