// These two forwarding paths depend on a specific slot projection not
// reached by either adoption fixture. Exercise them as a pair here.
use crate::pinned_plan as exact_plan;
use exact_plan::Code;
struct Derive{body:Code}
struct Plan{code:Vec<u8>,derives:Vec<Derive>}
impl Plan {
    fn code(&self,c:Code)->&[u8]{&self.code[c.offset as usize..(c.offset+c.len) as usize]}
}
pub fn compare(){
    let mut plan=Plan{code:vec![],derives:vec![Derive{body:Code{offset:0,len:0}}]};
    let mut state=0x719af743u32;
    let mut count=0;
    let mut decoded=0;
    let mut positive=0;
    let mut words=[0u64;96];
    let mut ends=[0;2];
    for i in 0..1_000_000{
        state=state.wrapping_mul(1664525).wrapping_add(1013904223);
        plan.code.clear();
        let mut n=0;
        let mut root=Code{offset:0,len:0};
        for j in 0..2{
            let begin=plan.code.len();
            let mask=state>>(j*12);
            if mask&1!=0{plan.code.extend([7,0,0,0,0])}
            if mask&2!=0{plan.code.extend([6,(mask>>2) as u8&1,0,0,0]);}
            if mask&8!=0{plan.code.extend([33,if mask&16==0{16}else{15}]);}
            if mask&32!=0{plan.code.extend([12,(mask>>6) as u8&1,0]);}
            if mask&128!=0{plan.code.extend([1,0])}
            plan.code.push(40);
            let body=Code{offset:begin as u32,len:(plan.code.len()-begin) as u32};
            if j==0{root=body;}else{plan.derives[0].body=body;}
            let bytes=plan.code(body);
            let m=crate::k::web_transaction_body_ops(bytes,&mut words[n..]).unwrap();
            let expected=exact_plan::bytecode::instructions(bytes).map(Result::unwrap)
                .flat_map(|op|[op.op as u64,op.args[0]]).collect::<Vec<_>>();
            assert_eq!(m,expected.len() as i64,"body {bytes:?}");
            assert_eq!(expected,&words[n..n+expected.len()],"body {bytes:?}");
            decoded+=1;
            n+=expected.len();
            ends[j]=n as u32;
        }
        let result=crate::k::web_transaction_route_name(&words[..n],&ends,0).unwrap();
        let want=only_reads_route_name(&plan,root,0);
        assert_eq!(result,i32::from(want),"case {i}: {:?} {ends:?}",plan.code);
        positive+=u32::from(want);
        count+=1;
    }
    println!("{}",serde_json::json!({"bodies":decoded,"route_names":count,"positive":positive}));
}
