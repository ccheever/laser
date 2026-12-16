#[allow(dead_code, unused_imports)]
mod k {
    include!(concat!(env!("LOC_WORK"), "/abi/loc.rs"));
}
mod cost_cases;
fn main() {
    if std::env::args().nth(1).as_deref() == Some("scale") {
        cost_cases::scale();
    } else {
        println!("{}", cost_cases::run(1_000_000));
    }
}
