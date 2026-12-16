from pathlib import Path
import shutil
here=Path(__file__).resolve().parent

def replace(s,name,body):
    assert s.count('fn '+name+'(')==1,name
    start=s.index('{',s.index('fn '+name+'('))
    end=start+1
    depth=1
    while depth:
        depth+=(s[end]=='{')-(s[end]=='}')
        end+=1
    return s[:start]+'{\n'+body+'\n}'+s[end:]

def install(fixture,work):
    folder=fixture/'loop/src/hourly'
    for file in ['dispatch.rs']:
        shutil.copy(work/'abi'/file,folder)
    shutil.copy(here/'catalog.rs',folder)
    (folder/'lo_port.rs').write_text((here/'port.rs').read_text()+'\n'+(here/'pick.rs').read_text()+(here/'allowance.rs').read_text())
    build=fixture/'loop/build.rs'
    build.write_text(build.read_text().replace('fn main() {',f'''fn main() {{
    println!(r"cargo:rustc-link-search=native={work}");
    println!("cargo:rustc-link-lib=static=dispatch");
    println!("cargo:rustc-link-lib=static=digest");'''))
    hourly=folder.with_suffix('.rs')
    s=hourly.read_text()+'\nmod lo_port;\n'
    s=replace(s,'commands','lo_port::commands(units,2,Tier::All)')
    s=replace(s,'commands_in','lo_port::commands(units,platform as u32,tier)')
    s=replace(s,'one_browser','let n=lo_port::binding::ffi::lo_dispatch_one_browser().unwrap();lo_port::hit("browser");n as usize')
    s=replace(s,'worker_count','count.map(usize::from).map_err(|e|lo_port::worker_error(e.to_string()))')
    s=replace(s,'from_counts','lo_port::processor(counts)')
    s=replace(s,'record_error','''let code=lo_port::binding::ffi::lo_dispatch_error(reason.as_bytes(),false).unwrap();
    lo_port::hit("error");
    command.status=["not_started","passed","failed","timed-out","skipped","interrupted"][code as usize].into();
    command.log_tail=Some(reason);
    code==5''')
    for name,flag in [('shared_preparation',1),('admitted_preparation',2)]:
        s=replace(s,name,f'''lo_port::binding::ffi::lo_dispatch_preparation(unit.is_some(),early,
            unit.is_some_and(|u|u.build_prepare.is_some()),unit.is_some_and(|u|u.tool_build.is_some()),
            unit.is_some_and(|u|early && artifact_key(Some(u),&u.check).is_some()),false).unwrap() & {flag} != 0''')
    hourly.write_text(s)
    deadline=folder/'deadlines.rs'
    s=replace(deadline.read_text(),'for_row','super::lo_port::limits(command,unit,recorded)')
    s=s.replace('.and_then(|u| u.id.strip_prefix("defects-"))\n            .filter(|platform| defects::PLATFORMS.contains(platform))',
        '.filter(|u| super::lo_port::binding::ffi::lo_dispatch_wrapper(u.id.as_bytes()).unwrap()).map(|u|&u.id[8..])')
    s=s.replace('reason.starts_with("budget-exceeded:")','super::lo_port::binding::ffi::lo_dispatch_error(reason.as_bytes(),true).unwrap()==3')
    s=s.replace('limits.run = limits.run.max(allowance);','''if super::lo_port::binding::ffi::lo_dispatch_extend(
                     limits.run.as_secs(),allowance.as_secs(),limits.run.subsec_nanos(),allowance.subsec_nanos()).unwrap() {
                    limits.run=allowance;
                }''')
    s=replace(s,'setting','super::lo_port::environment(name,default)')
    s=replace(s,'record_failure',(here/'failure.rs').read_text())
    s=replace(s,'interrupted','matches!(self,Self::Failure(reason,_) if super::lo_port::binding::ffi::lo_dispatch_error(reason.as_bytes(),false).unwrap()==5)')
    s=replace(s,'failed_output','''let mut result=[0;6];
        let mut dst=vec![0;32000];
        let n=super::lo_port::binding::ffi::lo_dispatch_failure(0,true,true,false,0,0,&[],log.as_bytes(),
            prefix.as_bytes(),&mut result,&mut dst).unwrap();
        assert_ne!(n,u32::MAX);
        dst.truncate(n as usize);
        Self::Failure(String::from_utf8(dst).unwrap(),Some(log))''')
    deadline.write_text(s)
    subset=folder/'subset.rs'
    s=subset.read_text()
    s=replace(s,'record_stem','super::lo_port::stem(revision,&self.units)')
    s=replace(s,'name','super::lo_port::spelling(self,false)')
    s=replace(s,'records','super::lo_port::spelling(self,true)')
    s=replace(s,'runs','super::lo_port::binding::ffi::lo_dispatch_runs(self as u32,unit.is_some_and(|u|u.daily)).unwrap()')
    for name,flag in [('label','false'),('record_directory','true')]:
        s=replace(s,name,f'super::lo_port::label(self.tier,{flag},self.subset.is_some(),self.commands.len(),self.full_count)')
    s=replace(s,'closure','super::lo_port::closure(after,selected,visit)')
    s=replace(s,'select',"""    if let Some((order,subset))=super::lo_port::pick(units,&self.commands,only,platform,self.tier)? {
            let mut commands:Vec<_>=self.commands.into_iter().map(Some).collect();
            self.commands=order.into_iter().map(|i|commands[i as usize].take().unwrap()).collect();
            self.subset=Some(subset);
        }
        Ok(self)""")
    subset.write_text(replace(s,'parse','super::lo_port::parse_tier(text)'))
