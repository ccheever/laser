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
    for file in ['dispatch.rs','digest.rs']:
        shutil.copy(work/'abi'/file,folder)
    shutil.copy(here/'catalog.rs',folder)
    shutil.copy(here/'port.rs',folder/'lo_port.rs')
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
    s=s.replace('value\n            .parse::<usize>()\n            .ok()', 'usize::try_from(super::lo_port::binding::ffi::lo_dispatch_setting(value.as_bytes()).unwrap()).ok()')
    deadline.write_text(s)
    subset=folder/'subset.rs'
    s=subset.read_text()
    s=replace(s,'record_stem','super::lo_port::stem(revision,&self.units)')
    s=replace(s,'parse','''Self::EVERY.get(super::lo_port::binding::ffi::lo_dispatch_parse(text.as_bytes()).unwrap() as usize)
        .copied().ok_or_else(||format!("--tier takes hourly, daily or all, not {text:?}"))''')
    s=replace(s,'runs','super::lo_port::binding::ffi::lo_dispatch_runs(self as u32,unit.is_some_and(|u|u.daily)).unwrap()')
    for name,flag in [('label','false'),('record_directory','true')]:
        s=replace(s,name,f'super::lo_port::label(self.tier,{flag},self.subset.is_some(),self.commands.len(),self.full_count)')
    s=replace(s,'closure','super::lo_port::closure(after,selected,visit)')
    s=replace(s,'select','''if only.is_empty() { return Ok(self); }
        let (seeds,subset)=super::lo_port::select(units,&self.commands,only,platform,self.tier)?;
        let rows:BTreeMap<_,_>=units.units.iter().map(|u|(&u.id,u)).collect();
        let after=publisher_dependencies(self.commands.iter().map(|c|c.units.first().map(|id|rows[id])));
        let keep=closure(&after,seeds.into_iter(),||{});
        self.commands=self.commands.into_iter().zip(keep).filter_map(|(c,k)|k.then_some(c)).collect();
        self.subset=Some(subset);
        Ok(self)''')
    subset.write_text(s)
