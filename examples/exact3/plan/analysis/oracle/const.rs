use exact_plan_analysis::delivery::BuildAuthority as Authority;
const DEV: Authority = Authority::development_linked();
const YES: bool = DEV.is_development();
const NO: bool = Authority::PRODUCTION.is_development();
fn main() {
    println!("{DEV:?} {YES} {NO}");
}
