use std::{future::Future,pin::pin,task::{Poll,Context,Waker}};
let mut inputs:Vec<String>=["","a","123","1+2$","%$4/5","٢,٣","ا1,5","1$$","$","א(12)a","a[א]","a((א)a)","א\u{2329}a〉","(א)\u{301}", "(\u{301}A)","a \u{2066}\u{301}\u{2069} א","[a(א]b)"," \t.","....","\u{301}1"].iter().map(|s|s.to_string()).collect();
for n in [62,63,64] {inputs.push(format!("א(א){}A{}", "(".repeat(n),")".repeat(n)));}
let mut seed=47u32;
let alphabet:Vec<char>="aاא1٢,+.$%()[ ]\u{301}\u{2068}\u{2069} ".chars().collect();
for n in 0..48 {
    inputs.push((0..n).map(|_| {seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);alphabet[(seed as usize)%alphabet.len()]}).collect());
}
for (j,text) in inputs.iter().enumerate() {
    let chars: Vec<char>=text.chars().collect();
    let orig: Vec<C>=chars.iter().copied().map(bidi_class).collect();
    let seq: Vec<usize>=(0..chars.len()).collect();
    for &(level,initial,eos) in &[(0,L,R),(1,R,L),(0,AL,L)] {
        let mut w=crate::work::Work::default();
        w.can_wait_for_shaping=true;
        let start=255-j%32;
        assert!(!w.due_chunk(start));
        let mut pending=0;
        let answer={
            let mut task=pin!(resolve(&seq,&orig,&orig,&chars,level,(eos,initial),&mut w));
            loop {
                if let Poll::Ready(v)=task.as_mut().poll(&mut Context::from_waker(Waker::noop())){break v}
                pending+=1;
            }
        };
        let mut left=1;
        while !w.due() {left+=1}
        let mut row=vec![initial as u32,eos as u32,direction(level) as u32,(pending*256+256-left-start-chars.len()) as u32];
        for (k,&c) in chars.iter().enumerate(){row.extend([orig[k] as u32,c as u32,answer[k] as u32]);}
        emit(&row);
    }
}
