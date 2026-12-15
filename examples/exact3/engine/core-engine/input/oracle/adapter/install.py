import os,shutil
from pathlib import Path as P

pkg=P('engine/core-engine')
def part(name):
    return P('oracle/adapter',name+'.rs').read_text()

def write(path,text):
    if not path.exists() or path.read_text()!=text:
        path.parent.mkdir(parents=True,exist_ok=True)
        path.write_text(text)

def body(text,name,new,indent='    '):
    pos=text.index('{',text.index('fn '+name+'('))+1
    end=text.index('\n'+indent+'}',pos)
    return text[:pos]+'\n'+new+text[end:]

def span(text,start,end,new,after=''):
    a=text.index(start,text.index(after))
    b=text.index(end,a)
    return text[:a]+new+'\n'+text[b:]

def submit(text):
    text=body(text,'needs_text_comparison','input_k::ce_input_needs_text_comparison(self.held_text,self.composing.len() as u32).unwrap()')
    text=body(text,'validate_refresh_input','''
        let result=input_k::ce_input_validate_refresh(target.is_some(),request,value.len() as u64,
            target.map_or(0,|t|t.revision),self.view.scene.snapshot().header.revision).unwrap();
        (result!=0).then(||Verdict::ALL[result as usize])''')
    text=span(text,'        if request != 0 || value.len() > 64','        let Some(id) = self.displayed','''
        let mut size=[0;2];
        let size=match input_k::ce_input_size(request,value.as_bytes(),&mut size).unwrap(){
            0=>None,1=>Some((f32::from_bits(size[0]),f32::from_bits(size[1]))),
            _=>return Verdict::AppRefused,
        };''')
    text=span(text,'                if kind == exact_scene::NativeEvent::IntrinsicSize','            }\n            _ => Ok(Event::Shown','''
                let step=|i,ok|input_k::ce_input_admit(kind as u32,revision,target.revision,generation,
                    target.generation,self.view.key_receiver_installed,self.view.sites.hover,i,ok).unwrap();
                let mut op=step(0,false);
                if op==34 {op=step(1,self.navigable(target,kind).is_some())}
                if op==33 {
                    let leave=exact_scene::NativeEvent::LocalLeave;
                    op=step(2,self.navigable(target,leave).is_some());
                    if op==32 {
                        if let Event::Native{request,value,..}=*input {
                            return Ok(Event::Native{target,kind:leave,request,value});
                        }
                    }
                }
                if op==32 { Ok(*input) } else { Err(Verdict::ALL[op as usize]) }''')
    text=body(text,'field_observation',part('submit'))
    text=span(text,'        if !self.view.sites.submit','        let Some(id) = self.displayed','''
        let op=input_k::ce_input_submit_field(self.view.sites.submit,revision,target.revision,generation,
            target.generation,self.receiver.refused.binary_search(&revision).is_ok()).unwrap();
        if op!=32 {return Verdict::ALL[op as usize]}''','fn submit_field(')
    return text

def inputs(text):
    text=text.replace('kind == exact_scene::NativeEvent::Key && len > MAX_NATIVE_KEY_BYTES','!input_k::ce_key_payload_bound(kind as u32,len as u64).unwrap()')
    text=text.replace('control.is_some_and(|c| c.eq_ignore_ascii_case("password"))','input_k::ce_input_password(control.unwrap_or_default().as_bytes()).unwrap()')
    text=span(text,'                if *request != 0 {','                let session = self.session.as_ref()', '''
                use exact_plan::EventKind;
                let op=input_k::ce_input_drag(*kind as u32,*request,false).unwrap();
                if op<32 {return Verdict::ALL[op as usize]}
                let event=EventKind::from_wire(op as u8).unwrap();''','kind @ (exact_scene::NativeEvent::LocalDrop')
    text=span(text,'                    if *kind == exact_scene::NativeEvent::LocalDropPreviewed','                }) else {','''
                    let op=input_k::ce_input_drag(*kind as u32,*request,true).unwrap();
                    if op<32 {return None}
                    delivery(EventKind::from_wire(op as u8)?)''')
    text=text.replace('crate::native::local_drop(', 'ce_local_drop(')
    text=body(text,'app_scheme','''
        let app=self.window.app.as_ref();
        input_k::ce_app_scheme(app.is_some(),app.map_or(0,|a|a.app_scheme()),self.window.local_app_scheme).unwrap()''')
    text=span(text,'        if const { SELECT & exact_core_plan::HOST_COMMANDS == 0 }','        self.resolve_host_commands();','''
        if !input_k::ce_take_host_commands(SELECT & exact_core_plan::HOST_COMMANDS!=0,self.view.status.in_flight()).unwrap(){
            return Vec::new()
        }''','fn take_host_commands(')
    text=text.replace('if !has_input && has_change {','if input_k::ce_input_text_kind(has_input,has_change).unwrap()==exact_plan::EventKind::Change as u32 {')
    text=span(text,'                if by_ms.is_none()', '                *by_ms = Some', '''
                let delta=by_ms.unwrap_or(0.);
                let before=session.now();
                if !input_k::ce_input_clock(by_ms.is_some(),self.timing.clock.is_some(),delta.to_bits()).unwrap()
                    || session.advance(delta).is_err(){return Verdict::AppRefused}''')
    return text+'\n'+part('local')

def install(rust,tree,abi):
    if not tree.is_dir():
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target','.lake'))
    dep=tree/pkg/'input-k'
    write(dep/'Cargo.toml','[package]\nname="input-k"\nversion="0.1.0"\nedition="2021"\n[lib]\npath="lib.rs"\n')
    write(dep/'lib.rs',(abi/'input.rs').read_text())
    os.environ['INPUT_ABI']=str(abi)
    write(dep/'build.rs','''fn main(){
        println!("cargo:rustc-link-search=native={}",env!("INPUT_ABI"));
        println!("cargo:rustc-link-lib=static=input");
        println!("cargo:rerun-if-changed={}/libinput.a",env!("INPUT_ABI"));
    }''')
    write(tree/pkg/'Cargo.toml',(rust/pkg/'Cargo.toml').read_text().replace('[dependencies]','[dependencies]\ninput-k={path="input-k"}',1))
    lock=(rust/'Cargo.lock').read_text()
    at=lock.index('dependencies = [',lock.index('name = "exact-core-engine"'))+len('dependencies = [')
    write(tree/'Cargo.lock',lock[:at]+'\n "input-k",'+lock[at:]+'\n[[package]]\nname = "input-k"\nversion = "0.1.0"\n')
    for file,patch in [('input',inputs),('submit',submit),('gesture_commit',lambda s:part('gesture')+'\n'+s[s.index('#[cfg(test)]'):])]:
        path=pkg/'src'/(file+'.rs')
        write(tree/path,patch((rust/path).read_text()))
