use crate::expr_k as k;
pub(crate) fn print(form:&str, args:&[impl AsRef<str>])->String {
    let mut data=Vec::new();
    for arg in args {
        let s=arg.as_ref();
        data.extend_from_slice(&u32::try_from(s.len()).unwrap().to_le_bytes());
        data.extend_from_slice(s.as_bytes());
    }
    k::write(|dst|k::web_expr_print(form.as_bytes(),&data,dst).unwrap()).unwrap()
}
pub(crate) fn conditional(condition:&str,yes:&str,no:&str)->String {
    k::write(|dst|k::web_expr_conditional(condition.as_bytes(),yes.as_bytes(),no.as_bytes(),dst).unwrap()).unwrap()
}
pub(crate) fn primitive_arity(op:Opcode)->Option<usize> {
    std::num::NonZeroU32::new(k::web_expr_arity(op as u32).unwrap()).map(|n|n.get() as usize)
}
pub(crate) fn primitive(op:Opcode,args:&[impl AsRef<str>],scalar:bool)->String {
    let right=args.get(1).map(|s|s.as_ref()).unwrap_or("");
    k::write(|dst|k::web_expr_primitive(op as u32,scalar,args[0].as_ref().as_bytes(),right.as_bytes(),dst).unwrap()).unwrap()
}
pub(crate) fn page_read(op:Opcode,id:u32)->Option<String> {
    k::write(|dst|k::web_expr_page(op as u32,id,dst).unwrap())
}
fn bits(v:&Entry)->u32 {
    v.scalar as u32 | ((v.option as u32)<<1) | ((v.needs_resource_projection as u32)<<2)
}
fn source(v:&Entry)->&str {
    v.binding.as_ref().map(|b|b.0.as_str()).unwrap_or(&v.js)
}
pub(super) fn merge_entries(no:&mut [Entry],yes:Vec<Entry>,test:&Entry,
    mut arms:Option<(&mut String,&mut String,String)>)->Checked<()> {
    if no.len()!=yes.len() {
        return Err("resource conditional arms need equal stack and local shapes".into());
    }
    for (i,(a,b)) in yes.iter().zip(no).enumerate() {
        let prefix=arms.as_ref().map(|v|v.2.as_bytes()).unwrap_or_default();
        let mut meta=[0;3];
        let text=k::write(|d|k::web_expr_merge(test.js.as_bytes(),source(a).as_bytes(),source(b).as_bytes(),
            prefix,i.try_into().unwrap(),bits(a),bits(b),arms.is_some(),&mut meta,d).unwrap()).unwrap();
        if meta[0]&8!=0 {
            let (end,mid)=(meta[1] as usize,meta[2] as usize);
            if let Some((yes,no,_))=arms.as_mut() {
                yes.push_str(&text[end..mid]);
                no.push_str(&text[mid..]);
            }
            *b=entry(text[..end].into(),meta[0]&1!=0);
            b.option=meta[0]&2!=0;
        }
        b.needs_resource_projection=meta[0]&4!=0;
    }
    Ok(())
}

pub(super) fn literal(value:&Value)->Option<String> {
    let (wrapped,v)=match value {
        Value::Option(Some(v))=>(true,&**v),
        _=>(false,value),
    };
    let (tag,bits,s)=match v {
        Value::Unit=>(0,0,""),
        Value::Bool(b)=>(1,*b as u64,""),
        Value::Number(n)=>(2,n.to_bits(),""),
        exact_plan::str_value!()=>(3,0,v.as_str().unwrap()),
        Value::List(_)=>(4,0,""),
        Value::Record(_)=>(5,0,""),
        Value::Option(None)=>(6,0,""),
        Value::Option(Some(_))=>(7,0,""),
    };
    k::write(|d|k::web_expr_literal(tag,wrapped,bits,s.as_bytes(),d).unwrap())
}

fn policy(op:Opcode,id:u32,checked:bool)->u8 {
    let mut dst=[0;512];
    let n=k::web_expr_policy(op as u32,id,checked,&mut dst).unwrap();
    if n == -3 {return 0;}
    assert!(n>0);
    dst[0]
}
pub(super) fn optional_result(f:Stdlib)->bool {
    policy(Opcode::Call,f as u32,false)&16!=0
}
pub(super) fn joins_strings(i:&Instruction)->bool {
    policy(i.op,i.args[0] as u32,false)&2!=0
}
fn instruction_policy(plan:&Plan,i:&Instruction)->u8 {
    let id=i.args[0] as u32;
    let checked=i.op==Opcode::LoadDerive && crate::derive::read_may_refuse(plan,id);
    policy(i.op,id,checked)
}
pub(super) fn ordered_instruction(plan:&Plan,i:&Instruction)->bool {
    instruction_policy(plan,i)&4!=0
}
pub(super) fn can_refuse(plan:&Plan,i:&Instruction)->bool {
    instruction_policy(plan,i)&8!=0
}

fn page_list_call(plan:&Plan,f:Stdlib,args:&[Entry])->Checked<Entry> {
    let mut data=Vec::new();
    for arg in args {
        data.extend_from_slice(&u32::try_from(arg.js.len()).unwrap().to_le_bytes());
        data.extend_from_slice(arg.js.as_bytes());
    }
    let js=k::write(|dst|k::web_expr_page_call(f as u32,&data,dst).unwrap()).unwrap();
    match f {
        Stdlib::Range=>Helper::Range.require(plan),
        Stdlib::Join=>Helper::CheckedJoin.require(plan),
        _=>{}
    }
    Ok(entry(js,matches!(f,Stdlib::Join|Stdlib::Sum|Stdlib::Includes|Stdlib::IndexOf)))
}
