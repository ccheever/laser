// @ref LLP 0002.003#36-benchmark-discipline — strong unverified baseline
fn main() {
    utf8_harness::run(
        "b-simdutf",
        utf8_harness::simdutf::validate,
        Some(utf8_harness::simdutf::implementation()),
    );
}
