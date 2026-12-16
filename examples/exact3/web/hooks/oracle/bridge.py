"""Run the adapter methods beside their stock counterparts in the owner fixture."""
import os,re,subprocess,tempfile
from pathlib import Path
import owner
from adapter.install import masks,adapter_row,bindings

def challenge(abi):
    # Change values *after* the foreign call, inside the generated binding.
    # Keep lengths, UTF-8, indices and enum discriminants well-formed.
    def probe(match):
        signature,name=match[0],match[1]
        change={
            'web_hooks_project':'result[0]^=1;',
            'web_hooks_defaults':'out_ret^=2;',
            'web_hooks_row_batch':'meta[9]^=16384;',
            'web_hooks_literal':'out_ret=0;',
            'web_hooks_dispatch':'out_ret=(out_ret+1)%3;',
            'web_hooks_row_kind':'out_ret=(out_ret+1)%3;',
        }.get(name)
        if 'Result<bool,' in signature:
            change='out_ret=!out_ret;'
        if not change and 'dst: &mut [u8]' in signature:
            change='if out_ret>0 { dst[0]=b\'~\'; }'
            if name=='web_control_emit':
                change='if op==7 {out_ret=0;} else '+change
        if not change:return signature
        return signature+'''
        crate::HIT.store(true,crate::Ordering::SeqCst);
        if crate::INJECT.load(crate::Ordering::SeqCst) {'''+change+'}'
    return re.sub(r'pub fn (web_\w+)\([^\n]*\{[^}]+?\n    let st = unsafe \{[^\n]+;\n    LaserError::from_status\(st\)\?;',probe,abi)

def source(work,src,dest):
    here=Path(__file__).parent
    original=(src/'control.rs').read_text()
    control=(here/'adapter/control.rs').read_text()
    emission=(here/'adapter/emission.rs').read_text()
    entries=re.findall(r'(?:pub(?:\(crate\))? )?fn (\w+)\(',control+emission)
    entries.remove('activation')
    names=set(entries)-{'intern','write','growth','emit','pack'}
    names.update(['default','cold_activation'])
    assert len(entries)==len(set(entries))
    harness=(here/'bridge.rs').read_text()
    assert names==set(re.findall(r'probe!\("(\w+)"',harness)),names
    # Share the stock harness's sibling fixtures and types. Only the
    # synthetic Plan's storage layout differs from the Cargo adapter.
    common=(here/'owner.rs').read_text().split('fn main()')[0]
    common=common[:common.index('mod k {')]+common[common.index('mod exact_plan {'):]
    raw=(work/'owner_reference.rs').read_text().replace('pub fn bounds(edit:', '''
    impl Edit {pub(crate) fn hook_range(&mut self)->&mut std::ops::Range<usize>{&mut self.range}}
    pub fn bounds(edit:''')
    common=common.replace('include!(concat!(env!("TMPDIR"), "/owner_reference.rs"));',raw)
    common+='''
use std::sync::atomic::{AtomicBool,Ordering};
static HIT:AtomicBool=AtomicBool::new(false);
static INJECT:AtomicBool=AtomicBool::new(false);
'''
    common+=challenge((work/'abi/hooks.rs').read_text())
    common+=masks(original,'ColdControls')+masks(original,'Hooks')
    flags=Path('../controls/oracle/adapter/flags.rs').read_text()
    common+='impl Hooks { '+flags[flags.index('fn control_reader'):]
    control=control.replace('crate::control_emission::','crate::via::').replace('crate::hook_ffi::ffi','crate::ffi')
    control=control.replace('plan.strings.iter()', '["z","exact-slider-fill"].iter()')
    control=control.replace('b.expr.offset, b.expr.len','0, plan.code.len() as u32')
    control=re.sub(r'fn (\w+)\(',lambda m:'fn via_'+m[1]+'(' if m[1] in names else m[0],control)
    control=control.replace('self.activation_body(', 'self.via_activation_body(')
    emission=emission.replace('extern crate hook_ffi;\nuse self::hook_ffi::ffi as k;','use crate::{RowHooks,ffi as k};')
    emission=emission.replace('    pub(crate) fn ','    pub(crate) fn via_')
    row=adapter_row((src/'control/emission.rs').read_text())
    defaults=row.split('fn default() -> Self {')[1].rsplit('}',1)[0].replace('Self {','RowHooks {')
    transfer=(here/'adapter/transfer.rs').read_text().replace('64 * 1024 * 1024','32')
    emission=transfer+emission
    for name in ['abi','libhooks.a']:
        (dest/name).symlink_to(work/name)
    pool=bindings(dest).split('const INTERN:')[-1]
    common+=control+'\nmod via {\nconst INTERN:'+pool+emission+'\npub fn defaults()->RowHooks{'+defaults
    common+='''
    pub fn limits() {
        assert_eq!(growth(1<<30),Some(1<<31));
        assert_eq!(growth(1<<31),Some(u32::MAX as usize));
        assert_eq!(growth(u32::MAX as usize-1),Some(u32::MAX as usize));
        assert_eq!(growth(u32::MAX as usize),None);
        let mut capacities=vec![];
        let s=write(|buf|{
            capacities.push(buf.len());
            if buf.len()<513{return Ok(-1)}
            buf[..513].fill(b'x');
            Ok(513)
        }).unwrap();
        assert_eq!(capacities,[256,512,1024]);
        assert_eq!(s,"x".repeat(513));
    }
}
'''
    (dest/'bridge.rs').write_text(common+harness)
    return names

def verify(work,src,run):
    with tempfile.TemporaryDirectory(dir=work,prefix='probe-') as path:
        dest=Path(path)
        names=source(work,src,dest)
        deps=owner.dependencies(work,src,run)
        return controls(dest,names,deps,run)

def controls(dest,names,deps,run):
    exe=dest/'bridge'
    args=['env','EXACT_CONTROL_AUDIT=1','rustc','--edition=2024','-Awarnings',dest/'bridge.rs',*deps,'-o',exe]
    run(*args)
    checked=run(exe).splitlines()
    windows=int(checked.pop().split('=')[1])
    assert windows>0
    assert sorted(checked)==sorted('checked '+n for n in names)
    refused=[]
    for name in sorted(names):
        run(*args,'--cfg',f'bypass="{name}"')
        result=subprocess.run([exe],capture_output=True,text=True)
        assert result.returncode==101 and 'ignored K return for '+name+'\n' in result.stderr,result.stderr[-600:]
        refused.append(name)
    return dict(checked=len(checked),window_cases=windows,refused=len(refused),entries=refused)

if __name__=='__main__':
    def run(*args):
        return subprocess.check_output(args,text=True)
    print(verify(Path(os.environ['TMPDIR']),Path(os.environ['RUST_TREE'])/'web/src',run))
