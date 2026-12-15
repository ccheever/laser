#[path="design_binding.rs"] mod fe_design;
#[path="design_adapter.rs"] mod via;
use exact_forma::{parse,history};
fn main(){
    let mut seed=0x2ca9351du32;
    let mut pick=|len:usize|{seed^=seed<<13;seed^=seed>>17;seed^=seed<<5;seed as usize%len};
    let mut accept=0;
    let mut refuse=0;
    let mut comparisons=0;
    let mut reversions=0;
    let mut old=parse("forma x\n\ntheme\n  a = 3px\n").unwrap();
    let mut now=old.clone();
    let words=["x","é","💬","a.b","1","","dark","_x","a-b","a\0b","X"];
    let values=["4px","a","false","", "1.25","\"x\"","#abc","$a","(x)","12ms","☀","-3"];
    let blocks=["theme","params","dials","axes","bad","icons"];
    let seps=[" = ","="," : "," == "];
    let indents=["  ","    "," ","","\t"];
    for i in 0..1_000_000{
        let src=if i%4==0{
            format!("forma x\n\n{}\n  {} = {}px\n",if pick(2)==0{"theme"}else{"params"},if pick(2)==0{"C.radius"}else{"a"},pick(50))
        }else{
            let mut src=format!("forma {}\n\n{}\n",words[pick(words.len())],blocks[pick(blocks.len())]);
            for _ in 0..pick(4){
                src+=indents[pick(indents.len())];src+=words[pick(words.len())];
                src+=seps[pick(seps.len())];src+=values[pick(values.len())];src.push('\n');
            }
            src
        };
        let result=parse(&src);
        assert_eq!(result,via::parse(&src),"case {i} {src:?}");
        if let Ok(new)=result{
            accept+=1;
            if i%64==0{
                let a=history::edits(Some(&old),Some(&new));
                let b=via::edits(Some(&old),Some(&new));
                assert_eq!(format!("{a:?}"),format!("{b:?}"),"edits {src:?}");
                comparisons+=1;
                let current=if pick(2)==0{&new}else{&now};
                let r=history::revert(&old,&new,current);
                let v=via::revert(&old,&new,current);
                assert_eq!(format!("{r:?}"),format!("{v:?}"),"revert {src:?}");
                reversions+=1;
                now=old;old=new;
            }
        }else{refuse+=1}
    }
    println!("{accept} {refuse} {comparisons} {reversions}");
}
