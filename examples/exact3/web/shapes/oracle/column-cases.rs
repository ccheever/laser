#[test]
fn shapes_extra_column(){
    struct Ins{op:Opcode,args:[u64;1]}
    struct Prop{kind:BindingKind,id:u16,written:bool}
    fn candidate(actual:u8,kind:u8,level:u32,count:u32,surface:bool,selected:bool)->Option<()>{
        // NODE
        Some(())
    }
    fn leaf(ops:Vec<Ins>)->Option<bool>{
        // LEAF
        Some(stringify)
    }
    fn safe(ops:Vec<Ins>)->Option<()>{
        // EFFECT
        Some(())
    }
    fn property(level:u32,hatch:bool,b:Prop,literal:Option<Value>)->Option<&'static str>{
        // PROPERTY
        Some("P")
    }
    for n in 0..256 {
        let mut v=n;
        let mut tags=vec![];
        while v>0 {tags.push(v%4);v/=4;}
        tags.reverse();
        let steps=tags.iter().map(|&t|Ins{op:match t{1=>Opcode::LoadSlot,2=>Opcode::Return,3=>Opcode::Call,_=>Opcode::Field},args:[1]}).collect();
        crate::observe::record(6,&tags,&[],match leaf(steps){Some(true)=>"T",Some(false)=>"S",None=>"X"});
    }
    for level in 0..3{
        for mask in 0..8{
            let (actual,surface,selected)=((mask&1) as u8,mask&2!=0,mask&4!=0);
            for n in 0..3 {
                let accepted=candidate(actual,1,level,n,surface,selected).is_some();
                crate::observe::record(7,&[level,actual as u32,1,surface as u32,n,selected as u32],&[],if accepted{"1"}else{"0"});
            }
        }
        for (role,kind,id) in [(0,BindingKind::Style,999),(1,BindingKind::Prop,PropId::Text as u16),(2,BindingKind::Prop,PropId::TestId as u16),(3,BindingKind::Style,StyleId::FlexDirection as u16),(4,BindingKind::Prop,PropId::Type as u16)]{
            for mask in 0..4 {
                let (hatch,written)=(mask&1!=0,mask&2!=0);
                for value in [None,Some(json!(123)),Some(json!("column")),Some(json!("button")),Some(json!("columnx")),Some(json!("buttonx"))]{
                    let answer=property(level,hatch,Prop{kind,id,written},value.clone()).unwrap_or("X");
                    let s=value.as_ref().and_then(Value::as_str);
                    let a=[level,hatch as u32,role,written as u32,value.is_some() as u32+s.is_some() as u32];
                    crate::observe::record(9,&a,&[s.unwrap_or("")],answer);
                }
            }
        }
    }
    for (tag,op) in [(0,Opcode::Return),(1,Opcode::LoadBound),(1,Opcode::LoadItem),(1,Opcode::LoadIndex),(2,Opcode::LoadDerive),(3,Opcode::LoadSlot),(3,Opcode::StoreSlot)]{
        for owner in 0..2{
            let ops=vec![Ins{op:Opcode::Return,args:[0]},Ins{op,args:[owner]}];
            crate::observe::record(8,&[0,0,tag,owner as u32],&[],if safe(ops).is_some(){"P"}else{"X"});
        }
    }
    crate::observe::record(8,&[],&[],if safe(vec![]).is_some(){"P"}else{"X"});
}

#[test]
fn shapes_extra_plan_and_json() {
    for i in 0..48 {
        shape_plan_case(i, crate::observe::record);
    }
    for (i,raw) in ["", "true", "null","false","-12","1.2e-7","-0","18446744073709551615",
                    "[1,2]","1e999",r#"{"b":1,"a":"\n","\u0062":2}"#,r#""\u0063olumn""#,
                    r#""button""#,r#""\uD800""#, " null x", r#""\uD83D\uDE00""#,
                    r#"{"a":[3,"\u0000",{}]}"#].iter().enumerate() {
        shape_values(i as u32,raw,crate::observe::record);
    }
    for size in [4095, 4096] {
        let raw = format!("\"{}\"", "x".repeat(size-2));
        let value: serde_json::Value = serde_json::from_str(&raw).unwrap();
        crate::observe::record(67, &[], &[&raw], &format!("S{value}"));
    }
    crate::observe::record(69,&[],&[],"[]");
    crate::observe::record(69,&[0,0],&[],"[[],[]]");
    crate::observe::record(70,&[],&[],"[]");
}
