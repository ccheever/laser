#[path="abi/generate.rs"] mod engine;
use std::cell::RefCell;

struct Cell {refused:Option<String>}
struct Gallery {source:(),cells:Vec<Cell>}
struct Source {text:Option<usize>}
struct Error {message:String,code:u32}
impl Error {fn is_warning(&self)->bool {false}}
fn describe(e:&Error)->String {e.message.clone()}
fn line_of(s:&str)->String {s.to_string()}
fn source(_: &(),_: &(),_: &(),_: &(),_: &(),_: &[Cell],only:Option<usize>)->Source {
    Source{text:only}
}
fn refuse(e:&[Error],_:&(),_:&Source,_:&(),_:&(),cells:&mut [Cell])->(bool,bool) {
    let code=e[0].code;
    let placed=code&1!=0;
    if placed {
        if let Some(c)=cells.iter_mut().find(|c|c.refused.is_none()){c.refused=Some("error".into());}
    }
    (placed,code>=4)
}

// Keep the loop and substitute a script for compile_path_all. The write
// log distinguishes an isolated cell from the entire gallery.
fn stock(mut cells:Vec<Cell>,events:&[u32],trace:&RefCell<Vec<u32>>)->Result<Gallery,String> {
    let (placed,file,shapes,compiler,inert,path)=((),(),(),(),(),());
    let write=|s:&Option<usize>|->Result<(),String>{
        trace.borrow_mut().push(s.map_or(1,|i|10+i as u32));
        Ok(())
    };
    let compile=|_:&(),_:bool|->Result<(),Vec<Error>>{
        let code=events.get(trace.borrow().len()-1).copied().unwrap_or(1);
        if code==1 {Ok(())}else{Err(vec![Error{message:"error".into(),code}])}
    };
    include!("loop.in")
}

fn compare(initial:&[u8],events:&[u32],print:bool) {
    let trace=RefCell::new(vec![]);
    let cells=initial.iter().map(|&x|Cell{refused:(x!=0).then(String::new)}).collect();
    let result=stock(cells,events,&trace);
    let mut want=trace.into_inner();
    want.push(match &result {Ok(_)=>3,Err(s) if s.contains(':')=>4,_=>5});
    let mut state=[0u64;4];
    let mut bitmap=initial.to_vec();
    let mut event=0;
    for (j,&expected) in want.iter().enumerate(){
        let op=engine::cli_generate(&bitmap,event,&mut state).unwrap();
        let id=state[2] as usize;
        assert_eq!(if op==2 {10+id as u32}else{op},expected,"{initial:?} {events:?}");
        if print {println!("S\t{bitmap:?}\t{event}\t{expected}");}
        if op>2 {break}
        event=events.get(j).copied().unwrap_or(1);
        if op==2 && event!=1 {bitmap[id]=1;event=2;}
        if op==1 && event!=1 && event&1!=0 {
            if let Some(c)=bitmap.iter_mut().find(|c|**c==0){*c=1;}
        }
    }
    if print {println!("E");}
    if let Ok(g)=result {assert_eq!(g.cells.iter().map(|c|c.refused.is_some() as u8).collect::<Vec<_>>(),bitmap);}
}

fn main(){
    for (initial,events) in [
        (&[][..],&[1][..]),(&[],&[2]),(&[],&[3,3]),(&[1,0,1,0],&[4,1,2,1]),
        (&[0,0],&[2,1,1]),(&[0,1,0],&[5,1,1]),(&[0,0],&[3,3,1]),
        (&[0,0,0],&[4,2,2,2,1]),(&[0,1],&[4,1]),(&[0,0],&[2,2,1,1]),
    ] {compare(initial,events,true);}
    let mut seed=42u32;
    let mut draw=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);seed>>16};
    let mut count=0;
    for _ in 0..4096 {
        let initial:Vec<u8>=(0..draw()%9).map(|_|(draw()%2) as u8).collect();
        let events:Vec<u32>=(0..48).map(|_|draw()%5+1).collect();
        compare(&initial,&events,false);
        count+=1;
    }
    println!("random {count}");
    let uses=[3,8,10];
    let ranges=[(1,8,12),(4,14,16)];
    let data=[1,8,12,4,14,16];
    for here in [false,true] {
        for line in 0..19 {
            let expected=if let Some(k)=uses.iter().position(|n|here && *n==line) {
                (1u64<<32)+k as u64
            } else if let Some(&(id,_,_))=ranges.iter().find(|(_,a,b)|here && (*a..=*b).contains(&line)) {
                (2u64<<32)+id as u64
            } else {0};
            assert_eq!(engine::cli_gallery_attribution(here,line,&uses,&data).unwrap(),expected);
            println!("A\t{here}\t{line}\t{expected}");
        }
    }
    for warnings in [&[][..],&[1],&[1,0],&[0,1],&[1,1,1],&[1,1,0,0]] {
        let n=warnings.iter().position(|&w|w==0).unwrap_or_default();
        assert_eq!(engine::cli_gallery_first_error(warnings).unwrap() as usize,n);
        println!("W\t{warnings:?}\t{n}");
    }
}
