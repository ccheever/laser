include!(concat!(env!("S"), "/abi/verdict.rs"));
fn main() {
    for v in exact_model::Verdict::ALL {
        assert_eq!(model_delivered(*v as u32), Ok(v.delivered()));
    }
    println!("matched all {} verdicts", exact_model::Verdict::ALL.len());
}
