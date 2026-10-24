// @ref LLP 0002.003#36-benchmark-discipline — expose simdutf's stopping position
fn main() {
    utf8_harness::run(
        "b-simdutf-errors",
        utf8_harness::simdutf::validate_errors,
        Some(utf8_harness::simdutf::implementation()),
    );
}
