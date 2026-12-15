#[derive(Clone,Copy)]
enum RegionKind {When,Each,Match}
struct Region {kind:RegionKind}
struct Scope {qualified_keys:bool}
fn emit(kind:RegionKind, n:usize, joined:bool, index:Option<String>, scope:Scope) -> Result<String,String> {
    let arms:Vec<String>=["[A]","[B]","[C]"].iter().take(n).map(|s|s.to_string()).collect();
    let region=Region{kind};
    let subject="subject";
    let indexed=joined && index.is_some();
    let row=if index.is_some() {"[v1,x1]"} else {"v1"}.to_string();
    let v="v1";
    let id=13;
    let key=||Ok::<_,String>("item{3}".to_string());
    Ok(include!("match.rs"))
}
fn main() {
    for (kind,tag) in [(RegionKind::When,0),(RegionKind::Each,1),(RegionKind::Match,2)] {
        for n in 0..=3 {
            for flags in 0..8 {
                let index=(flags&2!=0).then(||"x1".to_string());
                match emit(kind,n,flags&1!=0,index,Scope{qualified_keys:flags&4!=0}) {
                    Ok(text)=>println!("{tag}\t{n}\t{flags}\t{text}"),
                    Err(why)=>println!("{tag}\t{n}\t{flags}\t!{why}"),
                }
            }
        }
    }
}
