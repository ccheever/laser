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
    answer=part("inline","    pub fn answered<","    /// Render the next inline frame")
    answer=answer[answer.index("    {"):]
    queue=("type Queue=[u32;17]; fn push(q:&mut Queue,x:usize){assert_eq!(crate::k::term_inline_pending(q,true,x as u32).unwrap(),1);}" if adapted else
           "type Queue=std::collections::VecDeque<usize>; fn push(q:&mut Queue,x:usize){q.push_back(x);}")
    queue+="""
struct Receiver {queries:Queue}
struct Anchor(Option<i32>);
impl Anchor { fn set_anchor(&mut self,v:i32){self.0=Some(v);} }
impl Receiver {fn answered(&mut self,host:&mut Anchor,row:usize)
"""+answer+"}\n"
    return (queue+'#[derive(Clone,Copy,Debug)]\n'+rect+'''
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
    let mut r=Receiver{queries:Queue::default()};
    for (offset,row) in [(0,0x80000000usize),(1,0x80000001),(3,14),(2,1),(0,1),(usize::MAX,usize::MAX)] {
        push(&mut r.queries,offset);
        push(&mut r.queries,4);
        for n in [row,13,12] {
            let mut host=Anchor(None);
            let ok=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||r.answered(&mut host,n))).is_ok();
            println!("anchor {ok} {:?}",host.0);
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
