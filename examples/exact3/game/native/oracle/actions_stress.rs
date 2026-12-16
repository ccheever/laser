#[derive(PartialEq,Debug)]
struct Player(u8);
// SOURCE
mod port {
    use native as gn;
    use super::{Player,json_str};
    // ADAPTER
}
fn main(){
    let pieces=["",",",":","+","-","0","1","254","255","256","00000001"," 2:","👋","a:b","","a","9","0:ok,",",+1:b",",4:",",:","2:   ","\\","\"","\n"];
    let mut seed=77293u32;
    for case in 0..1_000_000 {
        let mut s=String::from("{\"held\":\"");
        for _ in 0..case%19 {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            s.push_str(pieces[(seed>>8)as usize%pieces.len()]);
        }
        s.push_str("\"}");
        let exact=parse_held_list(&s);
        let actual=port::parse_held_list(&s);
        assert_eq!(exact,actual,"{case} {s:?}");
        assert_eq!(format_held_list(&exact),port::format_held_list(&actual),"{case} {s:?}");
    }
    println!("1000000 held lists parsed and formatted");
}
