"""Per-entry return-path controls using independently specified empty inputs."""
from pathlib import Path
import re

# For the fixed observations below, these are the scalar results of the
# Rust operations (or the checked ABI's custody and capacity statuses).
# In particular an empty watch is stale, an empty scrub opens and the
# absent fingerprint directory set admits its first identity.
expected={
    'cli_fw_index':200,'cli_row_names':0,'cli_digest_of':64,
    'cli_fw_order':-2,'cli_fw_params_key':0,'cli_fw_render':0,'cli_fw_build':1,'cli_walk':2,'cli_fw_file':2,
    'cli_fw_fresh':2,'cli_fw_moved':True,'cli_params_design':False,
    'cli_app_params':True,'cli_slot_chains':False,'cli_walk_facts':2,
    'cli_sources_key':15,'cli_scrub_fold':True,'cli_fw_conflicts':0,
    'cli_fw_unopened':0,'cli_fw_frame':1,'cli_fw_varies':False,
    'cli_fw_touched':0,'cli_fw_rows':False,'cli_fw_diagnostic':3,
    'cli_write_checks':0,'cli_fingerprint':1,'cli_fw_visit':True,
    'cli_fw_external':True,'cli_fw_entry':9,'cli_fingerprint_read':-2,
    'cli_fw_session':1,'cli_fw_intern':0,'cli_fw_read':False,
}

def entries():
    # Discover the watch calls in the same Rust source and splices as the
    # integration, including the storage shim. Exclude producer functions.
    import integration as lane
    adapter='\n'.join(p.read_text() for p in lane.adapter.glob('*.rs'))
    adapter+='\n'+lane.walk_port(lane.original('walk'))+lane.scrub_port(lane.original('scrub'))
    adapter+='\n'+Path('oracle/integration.py').read_text()
    used=set(re.findall(r'\bfw::(cli_\w+)\(',adapter))
    assert used==expected.keys(),used^expected.keys()
    return used

def check_entries(src):
    code='\n'.join((src/('forma_'+name+'.rs')).read_text() for name in ('walk','check','scrub'))
    code+=(src/'fw.rs').read_text()
    used=set(re.findall(r'\bfw::(cli_\w+)\(',code))
    assert entries()<=used,entries()-used

def build(work,code):
    # Build both faulty implementations of every entry independently in
    # one crate. Keep the true binding from the integration, including
    # everything following the extern call, for the positive control.
    args={'u32':'0','u64':'0','i64':'0','bool':'false','&[u32]':'&[]','&[u8]':'&[]',
          '&mut [u32]':'&mut [0;400]','&mut [u8]':'&mut [0;400]','&mut [u64]':'&mut [0;400]',
          '&[CliFwField]':'&[]','&mut CliFwStore':'&mut Default::default()',
          'CliFwStore':'Default::default()','&[CliFwAtom]':'&[]',
          '&mut [CliFwAtom]':'&mut [Default::default();16]'}
    tests={}
    selected=entries()
    def patch(m):
        name,params=m[1],m[2]
        if name not in selected: return m[0]
        values=','.join(args[a.split(': ')[1]] for a in params.split(', '))
        result=str(expected[name]).lower()
        # A perturbation after the raw call must reach the consumer.
        # A caller that overwrites it with Rust's correct answer fails.
        marker='LaserError::from_status(st)?;'
        assert marker in m[0] and 'Ok(out_ret)' in m[0]
        positive=m[0].replace(marker,marker+'\n    out_ret = !out_ret;')
        skipped=m[0].split(' {\n')[0].replace('fn '+name,'fn skip_'+name)+' {\n    Ok('+result+')\n}'
        substituted=positive.replace('fn '+name,'fn answer_'+name).replace('Ok(out_ret)','Ok('+result+')')
        normal=m[0].replace('fn '+name,'fn normal_'+name)
        tests[name]=f'''{{
    let reference=ffi::normal_{name}({values}).unwrap();
    assert_eq!(reference,{result},"{name}");
    assert!(witness("{name}"));
    let accepted=|answer,called| called && answer==!reference;
    let actual=ffi::{name}({values}).unwrap();
    assert!(accepted(actual,witness("{name}")));
    let early=ffi::skip_{name}({values}).unwrap();
    let hit=witness("{name}");
    assert!(!hit && early==reference && !accepted(early,hit));
    let after=ffi::answer_{name}({values}).unwrap();
    let hit=witness("{name}");
    assert!(hit && after==reference && !accepted(after,hit));
    println!("{name} rejected skip and substitution");
}}'''
        return '\n'.join([normal,positive,skipped,substituted])
    body=re.sub(r'pub fn (cli_\w+)\((.*?)\) -> Result<\w+, LaserError> \{\n[\s\S]*?\n\}',patch,code)
    assert tests.keys()==selected,selected-tests.keys()
    probe='''
fn witness(name:&str)->bool {
    let log="control-hits.txt";
    let hits=std::fs::read_to_string(log).unwrap_or_default();
    if !hits.is_empty() {std::fs::remove_file(log).unwrap();}
    hits.lines().eq([name])
}
fn main(){
    let _=std::fs::remove_file("control-hits.txt");
    std::env::set_var("FW_SUCCESS_LOG","control-hits.txt");
'''
    (work/'controls.rs').write_text('#![allow(unused)]\nmod fw {\n'+body+'\n}\nuse fw::ffi;\n'+probe+'\n'.join(tests.values())+'\n}\n')
    return sorted(tests)
