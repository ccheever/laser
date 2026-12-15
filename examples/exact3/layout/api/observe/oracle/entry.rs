// Exercise the pinned method verbatim with all combinations of the fields it reads.
#![allow(unused_imports, unused_macros, dead_code)]
trait LayoutTree {}
impl LayoutTree for () {}
enum TxnEnd { Commit, Rollback(usize) }
struct Txn { ending:Option<TxnEnd>, removing:Option<()>, validating:bool, active:bool }
struct State { txn:Txn, current:Option<()> }
struct LayoutJob<T> { tree:T, state:State, applying:bool, writes:Vec<()> }
#[path="unfinished.rs"]
mod pinned;
fn input(f:u32) -> LayoutJob<()> {
    let txn=Txn { ending:match f&3 {1=>Some(TxnEnd::Commit),2=>Some(TxnEnd::Rollback(0)),_=>None},
        removing:(f&4!=0).then_some(()),validating:f&8!=0,active:f&16!=0 };
    LayoutJob {tree:(),state:State{txn,current:(f&32!=0).then_some(())},applying:f&64!=0,
        writes:if f&128!=0 {vec![()]}else{vec![]} }
}
fn main() {
    for f in 0..256 {
        if f&3!=3 {
            let reason=input(f).unfinished().unwrap_or("");
            println!("{f} {}",["","commit","rollback","removal","revalidation","turn","layout","batch of writes"].iter().position(|s|*s==reason).unwrap());
        }
    }
}
