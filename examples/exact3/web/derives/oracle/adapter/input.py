from pathlib import Path

def patch(s):
    s=s.replace('let mut inputs = BTreeSet::new();','let mut inputs = Vec::new();')
    a=s.index('    let mut pending = vec![code];')
    b=s.index('        let ops = instructions',a)
    s=s[:a]+'''    let mut pending = BodyWalk::new(plan.derives.len()+1);
    pending.push(code);
    while let Some(code) = pending.pop() {
'''+s[b:]
    start=s.index('                Opcode::LoadDerive\n')
    end=s.index('                Opcode::LoadResource =>',start)
    s=s[:start]+'''                Opcode::LoadDerive=>{
                    let (start,count)=scope.component_def.map_or((0,0),|(_,start,len,_)|(start,len));
                    let component=scope.component_def.is_some();
                    let page=page_derive(plan,id as usize).is_some();
                    let lazy=!page&&!conditional&&!component&&lazy_input(plan,id);
                    match web_derives_input(id,start,count,component,page,conditional,lazy).unwrap(){
                        0=>string(|b|web_derives_parameter(id-start,b)),
                        1=>{pending.push(plan.derives[id as usize].body);continue}
                        _=>call(plan,id,scope)?,
                    }
                }
'''+s[end:]
    s=s.replace('inputs.insert(projected','inputs.push(projected').replace('Ok(inputs.into_iter().collect())','Ok(unique(inputs))')
    start=s.index('/// True when validation root')
    end=s.index('/// Validation roots active',start)
    s=s[:start]+Path('oracle/adapter/input.rs').read_text()+'\n'+s[end:]
    s=s[:s.index('// Root refusal checks')]+s[s.index('fn candidate('):]
    return s
