use exact_game_core::data;
use exact_game_web::Session;
use exact_game_web_fixture::{Args, Drift};
use exact_game_web_store::resume_live;

fn main() {
    let mut seed = 0xa7723u32;
    for i in 0..12 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut s = Session::new(seed, 1);
        if i != 0 {
            let at = if i % 3 == 0 { 1 } else { 0 };
            let args = Args { panic_at: at, rest: seed & 1 != 0, ..Args::default() };
            s.bytes = data::encode(&args);
            s.bytes.extend(exact_game_drift::SEED.to_le_bytes());
            assert_eq!(s.make::<Drift>(), 0);
            if at == 1 { assert_eq!(s.advance(1), 2); }
        }
        println!("pub fn test_resume_{i}() -> bool:");
        for _ in 0..2 {
            let code = resume_live(&mut s);
            let failed = !s.message_bytes().is_empty();
            let poisoned = s.panicked();
            println!("\t// {seed} {:?}: {:?}", s.code, s.message);
            for (step, answer) in [(0, 3), (1, 4), (2, code)] {
                println!("\tif gws_resume(completed: {step}, failed: {failed}, poisoned: {poisoned})!={answer}: return false");
            }
        }
        println!("\treturn true");
    }
}
