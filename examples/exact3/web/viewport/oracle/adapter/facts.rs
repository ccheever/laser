use exact_plan_analysis::{viewport::{Pointer,Viewport},viewport_reads::{Reads,Constant}};

pub const FIELDS: [&str;10]=["devicePixelRatio","prefersColorScheme","prefersReducedMotion",
    "devicePosture","horizontalViewportSegments","verticalViewportSegments","width","height","pointer","accessibilityTextSize"];

pub fn mask(reads:&Reads)->u32 {
    flags(&FIELDS.map(|s|reads.reads(s)))
}

pub fn comparison(m:&mut Vec<u32>,s:&mut String,field:u32,op:exact_plan::Opcode,value:&Constant,holds:u32) {
    use exact_plan::Opcode::*;
    let op=match op {Lt=>0,Le=>1,Gt=>2,Ge=>3,Eq=>4,Ne=>5,_=>6};
    let (kind,a,b)=match value {
        Constant::Number(n)=>(0,n.to_bits() as u32,(n.to_bits()>>32) as u32),
        Constant::Str(v)=>{let a=s.len();s.push_str(v);(1,a as u32,v.len() as u32)},
        Constant::Bool(v)=>(2,*v as u32,0)
    };
    m.extend([field,op,kind,a,b,holds]);
}

pub fn facts(reads:&Reads,guard:bool,m:&mut Vec<u32>,s:&mut String,ranges:&mut Vec<(usize,usize)>)->u32 {
    let mut whole=0;
    let baked=Viewport::default();
    let selected=mask(reads);
    for (i,name) in FIELDS.iter().enumerate() {
        let field=i as u32;
        let query=k::web_viewport_query(selected,field,guard).unwrap();
        if query==0 {continue}
        if query==1 {
            if let Some(values)=reads.comparisons_for(name) {
                for v in values {
                    let holds=flags(&[Pointer::Fine,Pointer::Coarse,Pointer::None].map(|p|{
                        let mut sample=baked;
                        sample.preferences.pointer=p;
                        v.holds(&sample)
                    }));
                    let start=s.len();
                    comparison(m,s,field,v.op,&v.constant,holds);
                    ranges.push((start,s.len()-start));
                }
            } else {whole|=1<<i}
        } else if let Some(values)=reads.media_for(name) {
            for v in values {comparison(m,s,field,v.op,&v.constant,v.holds(&baked) as u32);}
        } else {whole|=1<<i}
    }
    whole
}
