"""Compare original and adapted methods with independent Rust profile flags."""
from pathlib import Path

def profile_source(crate, adapted):
    def part(module, start, end=None):
        s=(crate/"src"/(module+".rs")).read_text()
        i=s.index(start)
        return s[i:] if end is None else s[i:s.index(end,i)]
    rect=part("grid","pub struct CellRect","/// The screen.")
    pointer=part("pointer","/// What a cell coordinate")
    links=part("grid","    pub fn link(", "\n    }")+"\n    }"
    fields="links:Vec<u32>,link_bytes:Vec<u8>" if adapted else "links:Vec<String>"
    setup=('Grid {links:(1..=65536).collect(),link_bytes:data.clone()}' if adapted else
           'Grid {links:data.iter().map(|b|(*b as char).to_string()).collect()}')
    return ('#[derive(Clone,Copy,Debug)]\n'+rect+'''
struct Painted {
    layer:Option<CellRect>, runs:Vec<(u32,CellRect,String)>,
    hits:Vec<(u32,CellRect)>, scrollers:Vec<(u32,CellRect,f32)>,
}
'''+pointer+'\n#[derive(Debug)] struct Grid {'+fields+'}\nimpl Grid {\n'+links+'}\n'+
        Path("oracle/rectangles.rs").read_text().rstrip()[:-1]+'''
    for x in [i32::MAX, i32::MAX-1, i32::MIN, 0] {
        for w in [-1,0,1,2] {
            let rect=CellRect{x,y:0,w,h:1};
            for layer in [None, Some(rect)] {
                let p=Painted {layer, runs:vec![(4,rect,"aa".into())],
                    hits:vec![(5,rect)],scrollers:vec![(7,rect,0.)]};
                println!("pointer {:?} {:?}",std::panic::catch_unwind(|| hit_test(&p,x,0)).ok(),
                    std::panic::catch_unwind(|| scroller_at(&p,x,0)).ok());
            }
        }
    }
    let mut data=vec![b'a';65536];
    data[65535]=b'b';
    let mut grid='''+setup+''';
    for url in ["b","a","c","b","c"] {
        let value=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||grid.link(url))).ok();
        println!("link {value:?} {}",grid.links.len());
    }
}
''')

def compare(stock, crate, work, run):
    results=[]
    for adapted,src in enumerate((stock,profile_source(crate,True))):
        if adapted:
            src='#[allow(dead_code)] mod k {include!(env!("TERM_BINDINGS"));}\n'+src
        path=work/"profiles.rs"
        path.write_text(src)
        for i,(checks,debug) in enumerate([("yes","no"),("no","yes")]):
            run("rustc","--edition=2021","-O","-Coverflow-checks="+checks,
                "-Cdebug-assertions="+debug,path,"-L",work,"-lstatic=terminal","-o",work/"profiles")
            lines=run(work/"profiles").splitlines()
            if not adapted: results.append(lines)
            else: assert results[i]==lines, [(a,b) for a,b in zip(results[i],lines) if a!=b][:5]
    assert results[0]!=results[1]
    return {"checked_no_debug":len(results[0]),"wrapping_debug":len(results[1])}
