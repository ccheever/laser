use std::cell::Cell;
use exact_scene::text::{AxisOffer,Measurement,Paragraph,ResolvedStyle,StyledPlatform,TextRun};
use exact_scene::Metrics;
mod text {
    use exact_schema::{TextStyle, Paragraph, AxisOffer};
    // INPUT
}
mod stock {
    // STOCK
    pub fn open(p:Box<dyn StyledPlatform>)->Box<dyn StyledPlatform>{cached(p)}
}
mod candidate {
    use super::*;
    use std::{cell::RefCell,hash::{BuildHasher,RandomState}};
    const BUCKETS:usize=128;
    // CANDIDATE
    pub fn open(p:Box<dyn StyledPlatform>)->Box<dyn StyledPlatform>{cached(p)}
}
struct Tick(Cell<u32>,u32);
impl StyledPlatform for Tick {
    fn measure(&self,_:&Measurement<'_>)->Metrics {
        let n=self.0.get()+1;
        self.0.set(n);
        let mut bits=[(n as f32).to_bits(),12f32.to_bits(),(-0.0f32).to_bits()];
        bits[1+self.1 as usize%2]=edge(self.1/2,self.1);
        if self.1%37==0 {bits[0]=edge(self.1/37,self.1);}
        Metrics{width:f32::from_bits(bits[0]),height:f32::from_bits(bits[1]),baseline:f32::from_bits(bits[2])}
    }
}
fn edge(i:u32,seed:u32)->u32 {
    [0,0x80000000,0x7f800000,0xff800000,0x7fc01234,0xff9af638,1,0x80000001,
     seed,seed,seed,seed,seed,seed,seed,seed][i as usize%16]
}
// Keep the entire key and hash fixed except for text_box_edge.
// The first visit for each distinct paragraph must reach the platform.
fn edge_history(p:&dyn StyledPlatform)->[u32;4] {
    let style=ResolvedStyle::initial();
    let runs=[TextRun::new("edge",style)];
    let mut answer=[0;4];
    for (i,cap) in [false,true,true,false].into_iter().enumerate() {
        let mut paragraph=Paragraph::initial(style);
        if cap {paragraph.text_box_edge=exact_schema::TextBoxEdge::Cap;}
        let r=Measurement{runs:&runs,paragraph,width:AxisOffer::MaxContent,height:AxisOffer::MaxContent,
            exclusions:&[],atoms:Default::default()};
        answer[i]=p.measure(&r).width.to_bits();
    }
    answer
}

fn main(){
    let count=std::env::args().nth(1).unwrap().parse::<u32>().unwrap();
    let ticker=||Box::new(Tick(Cell::new(0),1));
    let want=edge_history(&*stock::open(ticker()));
    assert_eq!(want,[1f32.to_bits(),2f32.to_bits(),2f32.to_bits(),1f32.to_bits()]);
    let got=edge_history(&*candidate::open(ticker()));
    if got!=want {
        println!("cache mismatch {want:?} {got:?}");
        std::process::exit(17);
    }
    let mut seed=0x3758_u32;
    let mut tested=0;
    let mut group=0u32;
    while tested<count {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let ticker=||Box::new(Tick(Cell::new(0),group));
        let a=stock::open(ticker());
        let b=candidate::open(ticker());
        let text=match group%11 {
            0=>"".to_owned(),1=>"例\n\0🧭".to_owned(),2=>"x".repeat(256),3=>"x".repeat(257),
            _=>format!("{seed}"),
        };
        let width=match group%3 {
            0=>AxisOffer::Definite(f32::from_bits(edge(group/3,seed))),
            1=>AxisOffer::MinContent,
            _=>AxisOffer::MaxContent,
        };
        // Keep the keyed hash tuple identical within a history. Both real
        // RandomState instances then force the same eight-way collisions.
        for pair in 0..16u32 {
            let mut style=ResolvedStyle::initial();
            style.font_size=f32::from_bits(edge(group,seed));
            style.font_family=(pair%10) as u16;
            let value=f32::from_bits(edge(group/7,seed.rotate_left(pair)));
            match pair {
                10=>style.line_height=Some(value),
                11=>style.letter_spacing=value,
                12=>style.font_stretch=value,
                13=>style.font_variations=exact_schema::FontVariations::from_axes(&[(0x77676874,value)]),
                _=>{}
            }
            // Pair 1 changes only the final paragraph word from pair 0.
            if pair==1 { style.font_family=0; }
            let mut paragraph=Paragraph::initial(style);
            if pair==1 { paragraph.text_box_edge=exact_schema::TextBoxEdge::Cap; }
            if pair==14 {paragraph.text_indent=value;}
            let mut runs=[TextRun::new(text.as_str(),style),TextRun::new("tail",style)];
            let mut nr=1;
            let mut atoms=exact_schema::MarkupAtoms::default();
            let mut height=AxisOffer::MaxContent;
            let mut exclusions=&[][..];
            if pair==15 {
                match group%11 {
                    0=>nr=0,1=>nr=2,2=>runs[0].edges.start=value,3=>runs[0].edges.end=value,
                    4=>height=AxisOffer::MinContent,5=>height=AxisOffer::Definite(value),
                    6=>atoms.kinds="[]",7=>atoms.faces="🧭",8=>exclusions=&[()][..],
                    9=>runs[0].style.bold_text=true,
                    _=>runs[0].inline=Some(exact_schema::InlineBox{width:1.,height:1.,align:exact_schema::VerticalAlign::Baseline,shift:0.})
                }
            }
            let r=Measurement{runs:&runs[..nr],paragraph,width,height,exclusions,atoms};
            for _ in 0..2 {
                let ask=|p:&dyn StyledPlatform|{
                    let m=p.measure(&r);
                    [m.width.to_bits(),m.height.to_bits(),m.baseline.to_bits()]
                };
                assert_eq!(ask(&*a),ask(&*b),"case={tested} group={group} seed={seed} r={r:?}");
                tested+=1;
            }
        }
        group+=1;
    }
    let checked=slab_checks(count);
    println!("{tested} {checked}");
}

fn slab_checks(count:u32) -> u32 {
    let mut b=bucket_k::host::Session::new(1).unwrap();
    b.create(0).unwrap();
    let mut seed=0xcae3_u32;
    let mut data=[0;257];
    let mut key=[0;26];
    let mut answer=[0;3];
    let mut checked=0;
    for n in 0..count {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let len=match n%7 {0=>0,1=>256,2=>257,_=>(seed%257) as usize};
        for (j,c) in data[..len].iter_mut().enumerate(){*c=(j as u8).wrapping_add(seed as u8)&127;}
        if len!=0 && n%5==0 {data[len-1]=(n/5) as u8;}
        let text=&data[..len];
        key[17]=n;
        let offer=n%3;
        let bits=edge(n,seed);
        let result=[edge(n/3,seed),edge(n/7,seed.rotate_left(3)),edge(n/13,seed.rotate_left(11))];
        let code=b.candidate(0,1,len as u64,&key[..14],&key,false,0,0,2,0,0,0,offer,bits).unwrap();
        let want=if len>256 {u64::MAX} else {(match offer {1=>u32::MAX,2=>u32::MAX-1,_=>bits}) as u64};
        assert_eq!(code,want,"candidate {n} {seed}");
        assert_eq!(b.window_slot(0,u64::from(seed)).unwrap(),seed%128);
        let accepted=std::str::from_utf8(text).is_ok() && len<=256 && result.iter().all(|v|f32::from_bits(*v).is_finite());
        assert_eq!(b.commit(0,text,&key,offer,bits,result[0],result[1],result[2]).unwrap(),accepted,"commit {n} {text:?}");
        let hit=accepted && (offer!=0 || !f32::from_bits(bits).is_nan());
        assert_eq!(b.hit(0,text,&key,offer,bits,&mut answer).unwrap(),hit,"hit {n} {text:?}");
        if hit {assert_eq!(answer,result,"metrics {n}");}
        checked+=1;
    }
    checked
}
