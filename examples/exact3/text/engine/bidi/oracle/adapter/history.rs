// The stock parent keeps Rust enums. These are its ABI discriminants.
const LB:[C;49]=[AI,AK,AL,AP,AS,B2,BA,BB,BK,CB,CJ,CL,CM,CP,CR,EB,EM,EX,GL,H2,H3,HH,HL,HY,ID,IN,IS,JL,JT,JV,LF,NL,NS,NU,OP,PO,PR,QU,RI,SA,SG,SP,SY,VF,VI,WJ,XX,ZW,ZWJ];
fn pack(s:BreakState)->[u32;3] {
    let token=|t:Option<Token>| t.map_or(u32::MAX,|v|v.ch as u32|((v.class as u32)<<21)|((v.zwj_end as u32)<<27));
    [token(s.last),token(s.before),s.non_space.map_or(63,|c|c as u32)
        |((s.initial_quote_after_prefix as u32)<<6)|((s.numeric as u32)<<7)
        |((s.numeric_close as u32)<<8)|((s.ri_odd as u32)<<9)]
}
fn unpack(row:&[u32])->BreakState {
    let token=|v:u32| (v!=u32::MAX).then(||Token{
        class:LB[((v>>21)&63)as usize],
        ch:char::from_u32(v&0x1fffff).unwrap(),
        zwj_end:v>>27!=0,
    });
    let f=row[2];
    BreakState{last:token(row[0]),before:token(row[1]),non_space:LB.get((f&63)as usize).copied(),
        initial_quote_after_prefix:f&64!=0,numeric:f&128!=0,numeric_close:f&256!=0,ri_odd:f&512!=0}
}
