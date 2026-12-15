use exact_game_store::Sparse;
#[derive(Clone,Copy,Debug,PartialEq)]
enum Dep { Tick }
#[derive(Default)]
struct Reads { other: Vec<Dep> }
#[derive(Default)]
struct Scope { reads: Reads }
type ScopeTable=Sparse<Scope>;
fn main() {
    ORIGINAL
        let live=table.entry(high).as_ref().unwrap().reads.other.len();
        println!("{high} {} {} {} {live}",table.pages[0],table.pages[1],
                 u8::from(table.get(high).is_some()));
    }
}
