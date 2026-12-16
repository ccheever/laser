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
