use std::collections::BTreeSet;
use exact_plan::{Code,Opcode};
use super::{CeSpan,CeInspectScope,CeInspectDerive,CeInspectJob,CeActiveRegion,ce_inspect_exclusion};
#[derive(Clone,Copy,PartialEq)]
struct Id(u32);
struct EnclosingArm {id:Id,use_id:Option<Id>}
struct ResolvedNode<'a,'b> {args:&'a [Option<Code>],name:&'b str}
impl ResolvedNode<'_,'_> {
    fn argument(&self,i:u32)->Option<(&str,Code)>{Some((self.name,(*self.args.get(i as usize)?)?))}
}
struct Derive {owner:Option<Id>,body:Code}
struct Row{name:&'static str}
struct Plan{code:Vec<u8>,slots:Vec<Row>,resources:Vec<Row>,mutations:Vec<Row>,derives:Vec<Derive>}
impl Plan {
    fn str(&self,s:&'static str)->&'static str{s}
    fn code(&self,c:Code)->&[u8]{&self.code[c.offset as usize..(c.offset+c.len) as usize]}
}
fn span(c:Code)->CeSpan{CeSpan{first:c.offset,count:c.len}}
fn add(code:&mut Vec<u8>,bytes:&[u8])->Code{
    let offset=code.len() as u32;
    code.extend_from_slice(bytes);
    Code{offset,len:bytes.len() as u32}
}
fn load(op:u8,at:u32)->[u8;5] {
    let [a,b,c,d]=at.to_le_bytes();[op,a,b,c,d]
}
pub fn sweep()->usize{
    let engine=super::CeEngine{plan:1,session:1,..Default::default()};
    let mut plan=Plan{code:Vec::new(),slots:vec![Row{name:"z"},Row{name:"a"}],
        resources:vec![Row{name:"a"}],mutations:vec![Row{name:"β"}],derives:Vec::new()};
    let mut seed=0x5c71aa19u32;
    let mut count=0;
    for i in 0..=1_000_000 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        plan.code.clear();
        let depth=if i==1_000_000{4096}else{3};
        let parent=add(&mut plan.code,&load(6,seed&1));
        let offset=plan.code.len() as u32;
        plan.code.extend(load(7,0));
        let op=if i%2==0{(i/2) as u8}else{[6,7,8,10,11,43,44,45,47,50,51,52,53,56,57,58,59,60][seed as usize%18]};
        let operand=if seed&128==0{seed%4}else{seed};
        if op==0 {
            let value=[-0.0,0.0,f64::INFINITY,f64::NEG_INFINITY,f64::NAN,f64::from_bits(1)][seed as usize%6];
            plan.code.push(0);
            plan.code.extend(value.to_bits().to_le_bytes());
        } else if matches!(op,10|11|47) {
            plan.code.extend_from_slice(&load(op,operand)[..3]);
        } else {
            plan.code.extend(load(op,operand));
        }
        if i%7==0 {plan.code.truncate(plan.code.len()-(seed as usize%6))}
        if i%11==0 {plan.code.push(255)}
        let root=Code{offset,len:plan.code.len() as u32-offset};
        let mut args=Vec::new();
        let mut derives=Vec::new();
        plan.derives.clear();
        for n in 0..depth {
            let owner=if seed&16!=0{Some(Id(17))}else{None};
            let body=add(&mut plan.code,&load(7,if n+1<depth{n+1}else{0}));
            plan.code.extend([10,0,0]);
            plan.code.extend(load(44,0));
            let body=Code{len:13,..body};
            let arg=(seed&32!=0 && n==1 && depth<4).then(||add(&mut plan.code,&[10,0,0]));
            plan.derives.push(Derive{owner,body});
            args.push(arg);
            derives.push(CeInspectDerive{body:span(body),owner:owner.map_or(u64::MAX,|id|id.0 as u64),
                present:arg.is_some() as u32,argument:span(arg.unwrap_or_default())});
        }
        let node=ResolvedNode{args:&args,name:"p"};
        let caller=(seed&64!=0).then_some(Id(5));
        let arm=EnclosingArm{id:Id(17),use_id:caller};
        let reads=subject_reads(&plan,&node,parent,&[],&[]);
        let expected=subject_reads(&plan,&node,root,&[arm],&[reads]);
        let scopes=[CeInspectScope{id:17,arms:CeSpan{first:17,count:1},region:7,present:caller.is_some() as u32,
            caller:5,kind:2,subject:span(parent)},CeInspectScope{region:8,kind:0,subject:span(root),..Default::default()}];
        let live=[CeActiveRegion{region:7,arm:0,present:caller.is_some() as u32,caller:5}];
        let (mut order,mut paths)=([0;4],[0;8]);
        let reply=ce_inspect_exclusion(&engine,true,&plan.code,&scopes,&live,&derives,2,1,"zaaβ".as_bytes(),&[1,2,3,5],
            &mut order,&mut [0;4],&mut vec![0;args.len()],&mut vec![CeInspectJob::default();args.len()+1],
            &mut [0;2],&mut [CeSpan::default();2],&mut paths).unwrap();
        assert_eq!((reply.status,reply.scope),(2,1),"iteration {i}, {:?}",plan.code);
        let start=reply.reads.first as usize;
        let got:Vec<_>=paths[start..start+reply.reads.count as usize].iter()
            .map(|&r|["z","a","a","β"][order[r as usize] as usize]).collect();
        assert_eq!(expected,got,"iteration {i}, seed {seed}, {:?}",plan.code);
        count+=1;
    }
    count
}
