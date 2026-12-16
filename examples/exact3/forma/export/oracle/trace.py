from pathlib import Path


def instrument(c,dst,example):
    # Observe the stock trial boundary, without changing any result.
    path=dst/"export_batch.rs"
    code=path.read_text().replace("fn blamed(", "pub(crate) fn blamed(")
    code+='''
thread_local! {pub(crate) static TRACE:std::cell::RefCell<Vec<(usize,Vec<usize>,Vec<usize>)>>=Default::default();}
'''
    code=code.replace("        round += 1;",'''        round += 1;
        TRACE.with(|t|t.borrow_mut().push((at.text.len(),members.iter().map(|m|m.0).collect(),vec![])));''')
    code=code.replace("                    at.text = text;",'''                    TRACE.with(|t|t.borrow_mut().last_mut().unwrap().2.push(0));
                    at.text = text;''')
    code=code.replace("                at.refused.extend(blamed);",'''                TRACE.with(|t|t.borrow_mut().last_mut().unwrap().2.extend(blamed.iter().map(|b|b.0+1)));
                at.refused.extend(blamed);''')
    c.write(path,code)
    return example.replace("mod samples {","mod samples {mod projection {\n"+Path("check/oracle/design.rs").read_text()+Path("export/oracle/adapter/dial_packet.rs").read_text()+"\n}\n")

def tokens(c,path):
    s=path.read_text().replace("pub fn dtcg(", """pub fn dtcg(""")
    s=s.replace("                let mut exact = w.exact;", """                let input=json!([checked.name,c.name,source(f,t,&c.modes,c.dark),checked.values[c.tuple].css(),w.ty,w.value,w.exact,null,null,false,true]);
                let mut exact = w.exact;""")
    s=s.replace("            let (value, lossy) = colour_json(half);","""            let (value, lossy) = colour_json(half);
            let input=json!([checked.name,c.name,source(f,t,&c.modes,c.dark),half.css(),"color",value,{},checked.role,note,lossy,lossy||reads_as(&value,half)]);""")
    import re
    s,n=re.subn(r'(?m)^( +)insert\(\n( +)&mut tree,',r'\1OUT.with(|t|t.borrow_mut().push((input,Value::Object(token.clone()))));\n\1insert(\n\2&mut tree,',s)
    assert n==2
    c.write(path,s+"""
thread_local! {pub(crate) static OUT:std::cell::RefCell<Vec<(Value,Value)>>=Default::default();}
""")

def decisions(c,dst):
    path=dst/"export/reimport.rs"
    s=path.read_text()
    # Preserve the unmodified decision blocks. Supply synthetic directory
    # entries for private states that a checked design cannot construct.
    def between(begin,end):
        i=s.index(begin)
        return s[i:s.index(end,i)]
    sample="""
pub(crate) fn sample_explicit(theirs:Value,ours:Value)->Result<(),String>{
    let refuse=|s:String|s;
"""+between("            let axes = |d:","            b.to_string()")+"""
    Ok(())
}
pub(crate) fn sample_tuples(contexts:Vec<(String,Modes,bool)>)->Vec<(Modes,[String;2])>{
"""+between("    let mut tuples:","    let base_of =")+"""
    tuples
}
pub(crate) fn sample_plan(found:bool,present:bool,cells:&[u8])->Planned{
    let name=&"t".to_owned();
    let contexts:Vec<_>=(0..cells.len()).map(|i|((i+1).to_string(),false)).collect();
    let in_base=|_:&String|found;
    let their=true;
    let our=false;
    let one=Value::from(1);
    let two=Value::from(2);
    let value=|incoming:&bool,c:&str,_:&String|match (*incoming,cells[c.parse::<usize>().unwrap()-1]){
        (true,0)=>None,(true,2)=>Some(&two),_=>Some(&one)
    };
"""+between('        let refuse = |block: &str','        let overrides =')+"""
    let declared=present.then_some(0usize);
"""+between('        let Some(index) = declared','        let (now, decl)')+"""
    Planned::Kind(index,vec![])
}
"""
    c.write(path,s+sample)
    path=dst/"export.rs"
    c.write(path,path.read_text()+'\npub(crate) use reimport::{sample_explicit,sample_tuples,sample_plan};\n')

def narrow(c,dst):
    path=dst/"export/reimport.rs"
    s=path.read_text()
    i=s.index("            let light_moved =")
    j=s.index("            match line(modes, sides, false)",i)
    c.write(path,s+"""
pub(crate) fn sample_narrow(decl:&Token,tuples:&[(Modes,[String;2])],index:usize,under:&[&str],token_ops:&[Op],light:bool)->Option<Modes>{
    let (modes,sides)=&tuples[index];
    let tuple_of=|modes:&Modes|tuples.iter().find(|(m,_)|m==modes);
    let want=|c:&String|Some((c.clone(),()));
    let changed=|_:&String|light;
"""+s[i:j]+"""
    found
}
""")
    path=dst/"export.rs"
    c.write(path,path.read_text()+'\npub(crate) use reimport::sample_narrow;\n')

def proposals(c,dst):
    path=dst/"export/reimport.rs"
    s=path.read_text()
    def between(start,end):
        i=s.index(start)
        return s[i:s.index(end,i)]
    body="""
pub(crate) fn sample_proposals(decl:&Token,tuples:&[(Modes,[String;2])],under:Vec<&str>,values:&[Option<&str>])->(Value,Vec<u8>){
    let defaults=vec![("dark-style","a")];
"""+between("    let base_of =","    let modes_of =")+"""
    let get=|c:&str|values[c.parse::<usize>().unwrap()];
    let changed=|c:&str|get(c).is_some();
    let want=|c:&str|get(c).filter(|s|!s.is_empty()).map(|s|(s.to_owned(),()));
    let written=decl.name.value.clone();
    let input=proposal_input(decl,&under,tuples,&base_of,&changed,&|c|want(c).map(|(s,_)|s));
"""+between("        let text_of =","        let side_text =")+between("        let mut token_ops:","        for modes in narrow {").replace("in &tuples","in tuples")+"""
    let mut result=vec![];
    let word=|r:&mut Vec<u8>,n:usize|r.extend((n as u32).to_le_bytes());
    if let Some((c,e))=why{
        word(&mut result,3);word(&mut result,c.len());result.extend(c.as_bytes());result.extend(e.as_bytes());
    }else{
        for op in token_ops{
            let Op::SetToken{when,value,..}=op else{unreachable!()};
            let id=decl.whens.iter().position(|w|w.conds==when).map_or(0,|i|i+1);
            word(&mut result,1);word(&mut result,id);word(&mut result,value.len());result.extend(value.as_bytes());
        }
        for m in narrow{
            word(&mut result,2);word(&mut result,tuples.iter().position(|(t,_)|t==m).unwrap());
        }
    }
    (input,result)
}
"""
    c.write(path,s+body)
    path=dst/"export.rs"
    c.write(path,path.read_text()+Path("export/oracle/adapter/proposal_input.rs").read_text()+'\npub(crate) use reimport::sample_proposals;\n')
