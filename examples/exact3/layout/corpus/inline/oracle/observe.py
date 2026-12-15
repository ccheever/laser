"""Add taps at dependency returns in scratch. Keep all original assertions."""
from pathlib import Path
from workspace import put

def observe(src,ref):
    for module,kind,width in [('paragraph_runs',0,'width'),('text_properties',1,'200')]:
        p=module+'.rs'
        s=(ref/p).read_text()
        poll='job.step(&mut Budget::new(32))'
        assert s.count(poll)==1
        tap='''{
                let poll=job.step(&mut Budget::new(32));
                let (event,n)=match &poll {
                    Poll::Yielded=>(1,0), Poll::NeedsShaping(batch)=>(2,batch.requests.len()),
                    Poll::Done(_)=>(3,0), Poll::Refused(_)=>(4,0),
                };
                super::lc_tap::event(serde_json::json!(["poll",event,n]));
                poll
            }'''
        s=s.replace(poll,tap)
        s=s.replace('    loop {',f'    super::lc_tap::event(serde_json::json!(["start",{kind},{width},advance.to_bits()]));\n    loop {{',1)
        put(src/p,s.encode())
    seed=(ref/'seeds.rs').read_text()
    seed=seed.replace('lost.retain(|node| !already.contains(node));','''let before=lost.clone();
                        lost.retain(|node| !already.contains(node));
                        super::lc_tap::event(serde_json::json!(["lost",before,already,lost.len()]));''')
    seed=seed.replace('        if result.unpublished > 0 ||', '''        super::lc_tap::event(serde_json::json!(["omit",name,result.unpublished,result.difference.map(|d|d.to_string()),lost]));
        if result.unpublished > 0 ||''')
    seed=seed.replace('        if lost > 0 {','''        super::lc_tap::event(serde_json::json!(["skip",name,differing.contains(&name)]));
        if lost > 0 {''')
    put(src/'seeds.rs',seed.encode())
