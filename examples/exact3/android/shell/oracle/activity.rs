#![allow(non_camel_case_types)]
use exact_android_shell::post::{PostStatus, MAX_PENDING_HAPTICS};
include!(concat!(env!("ASH_ABI"), "/host.rs"));

fn main() {
    println!("\npub fn test_ash_activity() -> bool:\n\tfacets fuel");
    for a in [false, true] {
        for b in [false, true] {
            println!("\tif ash_android_load(activity: {a}, world: {b})!={}: return false", register(a,b));
        }
        for h in [-1, 0, 1] {
            println!("\tif ash_world_post(handle: {h}, has_text: {a})!={}: return false", post(h, Loan(a as usize)).unwrap());
            println!("\tif ash_world_event(handle: {h}, present: {a})!={}: return false", event(h, Loan(a as usize)).unwrap());
        }
    }
    for n in [0,1,31,32,33] {
        for [a,b,c] in [[n,35,36],[35,n,36],[35,36,n],[n,n,n]] {
            println!("\tif ash_world_limit(kinds: {a}, intensity: {b}, sharpness: {c})!={}: return false",
                limit(Loan(a), Loan(b), Loan(c)).unwrap());
        }
    }
    println!("\tvar dest: FixedArray[u8,160]=fixed_new()");
    for ((insets,tag),reason) in [(false,1),(false,2),(true,1),(true,3)].into_iter()
        .zip(include_str!(concat!(env!("ASH_ABI"), "/reasons.txt")).lines()) {
        println!("\tif ash_view_reason(insets: {insets}, refusal: {tag}, edit dest: dest.as_mut_slice())!={}: return false",reason.len());
        println!("\tif not dest.as_slice().eq_at(0,b\"{reason}\"): return false");
    }
    println!("\treturn true");
}
