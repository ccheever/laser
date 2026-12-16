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
