"""Early returns with the right scalar answer must still fail the call check."""
import os
import subprocess
import observed

# One fixed valid loan per entry. Mutating calls use an idempotent
# operation or a short loan whose state is unchanged.
CASES = {
    "ah_measure_start": ("&mut [0;6],0,&[0;32]","1"),
    "ah_measure_continue": ("&mut [1,0,0,32,32,0],1,1,0","4"),
    "ah_measure_runs": ("false,7","7u32.min(1)"),
    "ah_measure_fixed": ("&[],0,0,0,false,&mut []","false"),
    "ah_measure_measure_paragraph": ("&[],&[],0,0,&mut [],&mut []","-2"),
    "ah_measure_lookup": ("&mut [],&[],&[],&mut [0;3]","-1"),
    "ah_measure_insert": ("&mut [],&mut [],&[],&[0;3]","-1"),
    "ah_handle_dispatch": ("0,0,0,0,0","0i64!=0"),
    "ah_session_admit": ("1,&[1,1,0],&mut []","0"),
    "ah_core_engine_boot": ("&[511,0,1,1,0],&[],&[],&mut []","0"),
    "ah_session_route": ("9,&[11,7,0,0,0]","11u64.max(7)"),
    "ah_lib_boot_with_kept_and_ibc": ("0,&[0;5],false","0"),
    "ah_session_target": ("&[0;16],&[0;9]","false"),
    "ah_lib_quiet_interval": ("(-0.0f64).to_bits(),0","(-0.0f32).to_bits() as u64"),
    "ah_lib_pump_loader": ("&mut [],&[0;4]","(64u64<<32)|1"),
    "ah_index_reset": ("&mut [0]","true"),
    "ah_index_count": ("&[1,7,1]","[7u32].len() as u32"),
    "ah_index_get": ("&[1,7,1],1,9","u64::MAX"),
    "ah_index_set": ("&mut [0],&mut [],1,&[],true","0"),
    "ah_retained_update": ("&mut [1,7,1],&mut [42],7,&[42]","u64::from([42]!=[42])"),
    "ah_popped_view": ("2,2,0","[1u64,1].len() as u64"),
    "ah_popped_publish": ("&mut [0],&mut [],&[7,8]","[7u64,8].len() as u64"),
    "ah_label_reset": ("&mut [0,0],&mut [0]","true"),
    "ah_label_find": ("&[0,0],&[0],&[],0,2","u64::MAX"),
    "ah_label_put": ("&mut [0,0],&mut [0],&mut [],&mut [],&mut [3,2,1],3,b\"A\"","2"),
    "ah_session_edit": ("&mut [1,2],1,2","u64::from(std::collections::BTreeSet::from([2]).insert(2))"),
    "ah_session_member": ("&[1,9],9,false","std::collections::BTreeSet::from([9]).contains(&9)"),
    "ah_session_next": ("&[0],&[0],&mut [0,0],true","u64::MAX"),
}

def test(g):
    entries=observed.names(g)
    assert sorted(CASES)==entries
    src=(g.work/"abi/hybrid.rs").read_text()
    checks=[]
    for name in entries:
        args,rust=CASES[name]
        pos=src.index("{",src.index("pub fn "+name+"("))+1
        guard=f'''
        if std::env::var("AH_SAME").as_deref()==Ok("{name}") {{return Ok({rust});}}
        crate::SEEN.fetch_add(1,std::sync::atomic::Ordering::Relaxed);
'''
        src=src[:pos]+guard+src[pos:]
        checks.append(f'assert_eq!(k::{name}({args}).unwrap(),{rust},"{name}");')
    unit=g.work/"reference.rs"
    unit.write_text("mod k {\n"+src+"\n}\n"+"""
static SEEN:std::sync::atomic::AtomicU32=std::sync::atomic::AtomicU32::new(0);
fn main(){
"""+"\n".join(checks)+f"""
assert_eq!(SEEN.load(std::sync::atomic::Ordering::Relaxed),{len(entries)},"missing native dispatch");
}}
""")
    subprocess.run(["rustc","--edition=2021","-O","reference.rs","-L",".","-l","static=fields"],cwd=g.work,check=True)
    binary=g.work/"reference"
    subprocess.run([binary],check=True)
    for entry in entries:
        result=subprocess.run([binary],env=dict(os.environ,AH_SAME=entry),stderr=subprocess.PIPE)
        assert result.returncode and b"missing native dispatch" in result.stderr,entry
    return dict(command="rustc --edition=2021 -O reference.rs -L . -l static=fields",
                refused=entries,reason="matching result without native dispatch")
