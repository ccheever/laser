"""Observe Rust writer inputs and bytes in a disposable test crate."""
from suites import work,src,rust,runtime,assigned,checkout,suite
from adapter.install import masks
from pathlib import Path
import json

def wrap(s,marker,body):
    start=s.index(marker)
    indent=s[s.rfind('\n',0,start)+1:start]
    a=s.index('{',start)+1
    b=s.index('\n'+indent+'}',a)
    return s[:a]+'\nlet answer=(||{'+s[a:b]+'})();\n'+body+'\nanswer'+s[b:]

def capture():
    checkout()
    p=src/'control.rs'
    s=p.read_text()
    # These wrappers only observe inputs and the unmodified body result.
    s+=masks(s,'ColdControls')+masks(s,'Hooks')
    flags=Path('../controls/oracle/adapter/flags.rs').read_text()
    s+='impl Hooks { '+flags[flags.index('fn control_reader'):]
    s+=r'''
const AUDIT:bool=option_env!("EXACT_CONTROL_AUDIT").is_some();
fn trace(op:String,a:&str,b:&str,result:&str){
    use std::io::Write;
    let Some(file)=std::env::var_os("HOOK_TRACE") else {return};
    let mut f=std::fs::OpenOptions::new().create(true).append(true).open(file).unwrap();
    f.write_all(format!("{}\n",serde_json::json!([std::thread::current().name(),op,a,b,result])).as_bytes()).unwrap();
}
'''
    s=wrap(s,'fn activation_body(','''if let Ok(ref value)=answer{
        trace(format!("control 8 {} {}",self.mask(),adopting as u8),"","",value);
    }''')
    s=wrap(s,'pub(crate) fn bootstrap(','''if let Ok(ref value)=answer {
        trace(format!("control 9 {} {} {}",self.mask(),startup as u8+2*choices as u8,self.text_node.unwrap_or_default()),
            &self.gesture_targets,&self.gesture_keys,value);
    }''')
    s=wrap(s,'pub fn activation(self)', '''trace(format!("control 3 {} 0",self.mask()),"","",&answer);''')
    s=wrap(s,'pub fn bind_action(','''let m=shaped as u8+2*crate::active::events::multiple(plan) as u8+
        4*plan.handlers.iter().any(|h|crate::active::events::extended(h.event)) as u8;
        trace(format!("control 2 {} {m}",self.mask()),"","",&answer);''')
    s=wrap(s,'pub(crate) fn rows(','''for (i,v) in [answer.attrs.as_str(),&answer.record,&answer.binding,
        answer.rebind.as_deref().unwrap_or_default(),&answer.listeners,answer.press,answer.click,&answer.retire].into_iter().enumerate(){
        trace(format!("rows {} {} {i}",self.mask(),self.control_reader()),retire,"",v);
    }''')
    p.write_text(s)
    env=runtime()
    raw=work/'observations.jsonl'
    raw.write_text('')
    env['HOOK_TRACE']=str(raw)
    result=assigned('capture',env)
    cases={}
    for line in raw.read_text().splitlines():
        name,op,a,b,s=json.loads(line)
        key=op,a,b
        assert cases.setdefault(key,s)==s
    assert cases
    (work/'observed.tsv').write_text(''.join(f'{op}\t{a.encode().hex()}\t{b.encode().hex()}\t{len(s.encode())}\t{s.encode().hex()}\n' for (op,a,b),s in sorted(cases.items())))
    print(len(cases),'observed',flush=True)
    return result

if __name__=='__main__':
    checkout()
    suite('stock-full-dependent','',runtime(),'exact-web-routes-check')
    capture()
