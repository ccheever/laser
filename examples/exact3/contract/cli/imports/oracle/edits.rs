#[path="abi/imports.rs"] mod cli_k;
mod original {include!("original.rs");}
use original::UseLine;
include!("apply.rs");

fn hex(bytes:&str)->String {
    bytes.bytes().map(|b|format!("{b:02x}")).collect()
}

fn main(){
    let mut state=92314u64;
    let mut random=|count:usize|{
        state=state.wrapping_mul(6364136223846793005).wrapping_add(1);
        (state>>32) as usize%count
    };
    let atoms=["","\n","\r","\r\n","\u{feff}","\u{2003}","\t","// note\n","//",
        "use X from \"a\" // tail\n","use ","from \"","\"","é","\0","// last",
        "component A\n","from \".\"\r\n","  ","\u{00a0}use α from \"β\""];
    let changes=["", "use A from \"./a\"", "use B from \"./b\"", "a","//c","  \n", "from \"", "from \"x\"\t", " \r"];
    let counts=if std::env::args().any(|a|a=="--large") {1_000_000} else {48};
    for i in 0..counts{
        let mut src=String::new();
        for _ in 0..random(10) { src.push_str(atoms[random(atoms.len())]); }
        let mut edits=Vec::new();
        for _ in 0..random(6) {
            let line=match random(7) {0|1=>None,2=>Some(u32::MAX),n=>Some((n-3) as u32)};
            edits.push(UseLine{line,text:changes[random(changes.len())].into()});
        }
        let want=original::apply(&src,&edits);
        let got=apply(&src,&edits);
        assert_eq!(got,want,"sample {i}: {src:?} {edits:?}");
        if counts<1000 {
            let mut text=String::new();
            let mut cells=Vec::new();
            for e in edits {
                text.push_str(&e.text);
                cells.extend([e.line.is_some() as u32,e.line.unwrap_or_default(),text.len() as u32]);
            }
            println!("{}\t{}\t{:?}\t{}",hex(&src),hex(&text),cells,hex(&want));
        }
    }
    if counts>=1000 {println!("{counts} edits");}
}
