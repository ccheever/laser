mod fw {include!("abi/watch.rs");}
include!("adapter.rs");
impl Names {
    fn key(&self,text:&str)->String {
        let mut fields=Fields::default();
        fields.add(29,text);
        fields.write(self)
    }
}
include!("value.rs");

const NAMES:&[&str]=&["Ink","-EXACT-Canvas","foo_bar","a.b","tok-1","a","-exact-orange","D","d","name","B","aa","abc","ff","i","K"];

fn main(){
    let index=Names::new(NAMES.iter().copied());
    let corpus=["","-exact-INK","-EXACT-CANVAS","Canvas","-exact-orange","a.b a.b","4px","-5","+6",
        "2.3","1e-4","2.3em","-.5","--4","rgb(1 2 3)","a#ff","a","a..","....","..5.2...",
        "1e.4","NaN.","\u{2003}Ink\u{3000}","oklch","oklab","lab(","lch(","color","hsl","light-dark()",
        "0.6%","calc(foo_bar + tok-1)","abc/ff","2e-","1.2.3","12.","-.","param.X","d D","lib.token","   "];
    for s in corpus {
        let value=original(NAMES,s);
        assert_eq!(index.key(s),value,"{s}");
        let class=match value.as_str(){"colour"=>1,"number"=>2,"length"=>3,"other"=>4,_=>5};
        let trimmed=s.trim();
        let start=if trimmed.is_empty(){0}else{trimmed.as_ptr() as usize-s.as_ptr() as usize};
        let mut dst=vec![start,start+trimmed.len(),class];
        let fold=|x:&str| {
            let lower=x.to_ascii_lowercase();
            lower.strip_prefix("-exact-").unwrap_or(&lower).to_owned()
        };
        for word in s.split(|c:char| !(c.is_ascii_alphanumeric() || "-_.".contains(c))) {
            if NAMES.iter().any(|n|fold(n)==fold(word)) {
                let offset=word.as_ptr() as usize-s.as_ptr() as usize;
                dst.extend([offset,offset+word.len()]);
            }
        }
        println!("{}\t{}\t{}",s.as_bytes().iter().map(|b|format!("{b:02x}")).collect::<String>(),
            dst.iter().map(usize::to_string).collect::<Vec<_>>().join(","),value);
    }
    let mut seed=18481u32;
    let parts=["0","1","-","..","1e","E-2","e+3","+","-exact-","Ink","ink","é","_",".","calc(","\n","\t","\u{2003}","-.5","(","_bar","#","a","D","  ","Canvas","px","rgb","%","\u{0}","\"","iNf","nan","infinity","orange"];
    let mut s=String::new();
    let mut compared=0;
    for i in 0..1_000_000 {
        compared+=1;
        s.clear();
        for _ in 0..i%12 {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            s.push_str(parts[(seed>>12)as usize%parts.len()]);
        }
        assert_eq!(index.key(&s),original(NAMES,&s),"{i}: {s:?}");
    }
    eprintln!("compared {compared} retention values");
}
