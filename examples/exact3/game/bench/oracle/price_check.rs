use exact_game_bench::{copies::{self, Cadence, Cell, Moving},joins};
#[allow(non_snake_case,unused)]
mod k { include!(env!("LANE_ABI")); }
include!(env!("REPORT_SOURCE"));

fn main() {
    let mut seed=0x52611a73u64;
    let mut next=|| {seed^=seed<<13;seed^=seed>>7;seed^=seed<<17;seed};
    let edges=[0.,-0.,f64::INFINITY,f64::NEG_INFINITY,f64::NAN,f64::from_bits(1),-1.,1.];
    let mut count=0;
    let mut baselines=0;
    for turn in 0..4096 {
        let big=exact_game_bench::SIZES[1];
        let mut raw=||{
            let bits=next();
            if turn<8 {edges[turn]} else if bits&7==0 {edges[(bits>>3) as usize%8]}
            else {f64::from_bits(bits)}
        };
        let mut copied=Vec::new();
        let mut joined=Vec::new();
        for cell in copies::cells().into_iter().cycle().take(120) {
            let (tick,journal)=(raw(),raw());
            if turn>=8 && raw().to_bits()&3==0 {continue}
            copied.push((cell,copies::Times{tick,hash:0.,restore:0.,journal,journal_bytes:0}));
        }
        for i in 0..32 {
            let each=raw();
            if turn>=8 && raw().to_bits()&3==0 {continue}
            let shape=joins::Shape{entities:if i&1!=0 {big}else{1},one_in:if i&2==0 {1}else{4}};
            joined.push(joins::Row{shape,rows:if i&4==0 {64}else{512},write:i&8==0,
                law:Default::default(),counts:Default::default(),iter:0.,each,hand:0.,packed:0.});
        }
        let expected=original(&copied,&joined,big);
        let mut times=Vec::new();
        for (i,(cell,t)) in copied.iter().enumerate() {
            let row=copy_time(cell,t);
            assert_eq!(prior(&copied[..i],*cell,t).to_bits(),baseline(&times,&row).to_bits());
            times.push(row);
            baselines+=1;
        }
        let inputs:Vec<_>=joined.iter().map(join_time).collect();
        let r=summary(&times,&inputs,big);
        let got=[r.clustered,r.wide,r.narrow,r.jwide,r.jnarrow,r.fullwide,r.fullnarrow,
            r.fulljwide,r.fulljnarrow,r.ratio,r.dearer,r.every,r.quarter,r.best];
        for (a,b) in expected.into_iter().zip(got) {
            assert!(a.is_nan() && b.is_nan() || a.to_bits()==b.to_bits(),"{turn} {a} {b}");
            count+=1;
        }
    }
    println!("{count} {baselines}");
}
