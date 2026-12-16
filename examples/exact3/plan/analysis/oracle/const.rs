use exact_plan_analysis::delivery::BuildAuthority as Authority;
const DEV: Authority = Authority::development_linked();
const YES: bool = DEV.is_development();
const NO: bool = Authority::PRODUCTION.is_development();
fn main() {
    println!("{DEV:?} {YES} {NO}");
    let dev = std::hint::black_box(Authority::development_linked());
    let prod = std::hint::black_box(Authority::PRODUCTION);
    println!("{dev:?} {} {}", dev.is_development(), prod.is_development());
}
