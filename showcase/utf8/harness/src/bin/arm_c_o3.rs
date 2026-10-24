// @ref LLP 0002.003#36-benchmark-discipline — Laser C emitter with clang -O3
fn main() {
    utf8_harness::run("c-laser-o3", utf8_harness::laser::validate_o3, None);
}
