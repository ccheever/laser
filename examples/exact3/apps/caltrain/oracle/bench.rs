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
    });

    // Exercise the measured platform through the same engine on both sides.
    use exact_engine_api::Engine;
    let encoded = caltrain::build().unwrap().encode();
    let decode = || exact_plan::Plan::decode(black_box(&encoded)).unwrap();
    compare(
        "boot",
        1,
        || caltrain::boot(decode()).unwrap().url(),
        || port::boot(decode()).unwrap().url(),
    );
}
