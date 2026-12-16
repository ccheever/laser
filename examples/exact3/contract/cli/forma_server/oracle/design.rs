#![allow(dead_code,unused_imports)]
mod k {include!("design_abi/design.rs");}
include!("lex_reference.rs");
mod exact_forma {
    use super::k;
    pub use stock::*;
    include!("convert.rs");
    #[cfg(test)]
    pub fn apply_all(src:&str,ops:&[Op],vocab:&Vocab)->Result<Edited,Vec<Diagnostic>>{
        let edited=stock::apply_all(src,ops,vocab)?;
        assert_eq!(parse(&edited.text), stock::parse(&edited.text), "imported design");
        Ok(edited)
    }
    pub fn check(src:&str,vocab:&Vocab)->Result<Folding,Vec<Diagnostic>>{
        check_design(parse(src)?,vocab)
    }
}

#[cfg(test)]
include!("direct.rs");

#[cfg(not(test))]
fn main(){
    let count:usize=std::env::args().nth(1).unwrap().parse().unwrap();
    let mut seed=173u64;
    let mut done=0usize;
    let blocks=["","theme","axes","icons","dials","exports","components","?", "theme // x"];
    let values=["#abc","12px","space.md","calc(space.md * 2)","'x // y'","()","α","", "dark", "light-dark(#fff,#222)","\t","1 //a","b="];
    for i in 0..count{
        seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let r=(seed>>12) as usize;
        let block=blocks[r%blocks.len()];
        let v=values[(r>>4)%values.len()];
        let c=char::from((i/12) as u8);
        let s=match i%12 {
            0=>format!("forma x\n\naxes\n  dark-style = dim | black  under scheme=dark\n\ntheme\n  gap: length = 8px\n    when dark-style=black: {v}\n"),
            1=>format!("forma a{r}\r\n{block}\r\n  token = {v}\r\n"),
            2=>format!("forma a{r}\n{block}\n\t{v}"),
            3=>format!("forma t\n{block}\n  token = {c}"),
            4=>format!("forma x\ntheme\n  gap = {}{v}{}", "(".repeat(r%65), ")".repeat((r>>8)%65)),
            5=>format!("forma x\ndials\n  a: length = {r}px\n"),
            6=>format!("forma x\ntheme\n  a = {r}\n    when axis=b: {v}\n"),
            7=>format!("forma x\n{block}\n  a = a | b\n\n  b = {v}"),
            8=>format!("{c}"),
            9=>format!("forma {c}\n{block}\n  a = {r}"),
            10=>format!("forma x\ncomponents\n  Card\n    a: length = {r}px"),
            _=>format!("forma app\ntheme\n  a{r} = {v}\n"),
        };
        let (lines,errors)=lex::lines(&s);
        let mut rows=vec![0;(lines.len()+errors.len())*6];
        let n=k::forma_lines(s.as_bytes(),&mut rows).unwrap() as usize;
        assert_eq!(n,lines.len()+errors.len(),"lines #{i}: {s:?}");
        let(mut good,mut bad)=(lines.iter(),errors.iter());
        for a in rows.chunks_exact(6){
            let text=&s[a[1] as usize..a[2] as usize];
            if a[0]==1 {
                let e=bad.next().unwrap();
                assert_eq!((e.line,e.col),(a[4],a[5]),"indent #{i}: {s:?}");
            }else{
                let l=good.next().unwrap();
                assert_eq!((a[0],text,a[3] as usize,a[4],a[5]),(0,l.text.as_str(),l.indent,l.line,l.col),"lines #{i}: {s:?}");
            }
        }
        assert_eq!(exact_forma::parse(&s),stock::parse(&s),"parse #{i}: {s:?}");
        assert_eq!(exact_forma::format(&s),stock::format(&s),"format #{i}: {s:?}");
        done+=1;
    }
    println!("forma_lines {done}\nforma_parse {done}\nforma_format {done}");
}
