from pathlib import Path
import os, shutil, subprocess

lane = Path(os.environ["LANE_ROOT"])
work = lane / "scratch"
overlay = work / "overlay"
src = overlay / "js/ibex/src"


def reset():
    (src.parent / "build.rs").unlink(missing_ok=True)
    if not overlay.exists():
        subprocess.run(["cp", "-cR", lane / "rust", overlay], check=True)
    shutil.copytree(lane / "rust/js/ibex/src", src, dirs_exist_ok=True)


def harvest():
    reset()
    inputs = (src / "wire/string_tests.rs").read_text()
    inputs = inputs.replace("    let frame =", """
    let (raw, wide, _, _) = unsafe {
        ibex_vm::string::string_parts(&vm.heap, value.as_ptr().unwrap())
    };
    capture(raw, wide);
    let frame =""").replace("    for limit in [expected.", """
    capture(&raw, true);
    for limit in [expected.""")
    (src / "wire/harvest.rs").write_text(inputs + Path("oracle/harvest.rs").read_text()
        + '\nmod wire_vectors { use super::super::*;\n' + Path("oracle/wire.rs").read_text().replace("use super::*;", "") + "}\n")
    with (src / "wire.rs").open("a") as f:
        print("#[cfg(test)] mod harvest;", file=f)




def adapt(abi):
    reset()
    with (src / 'lib.rs').open('a') as f:
        print(f'#[path="{abi}/ibx.rs"] mod k;', file=f)
        print(f'#[link(name="ibx",kind="static")] unsafe extern "C" {{}}', file=f)
    shutil.copy('oracle/adapter/strings.rs', src / 'wire/strings.rs')
    (src.parent / "build.rs").write_text(
        'fn main() {println!("cargo:rustc-link-search=native=' + str(abi) + '");}\n')
    replace_bodies('wire')
    engine()


def replace_bodies(stem):
    import re
    path = src / (stem + '.rs')
    code = path.read_text()
    patch = Path('oracle/adapter',stem+'.rs').read_text()
    for fn in re.finditer(r'^fn (\w+)\(.*?^}',patch,re.S|re.M):
        name = fn[1]
        old = re.compile(r'^( *)[^\n]*?\bfn '+name+r'\(.*?^\1}',re.S|re.M).search(code,code.index('impl ReplyWriter') if name=='finish' else 0)
        assert old,name
        opening = code.index('{',old.start())
        body = fn[0].split('{',1)[1]
        code = code[:opening+1]+body+code[old.end():]
    path.write_text(code)


def extra_harvest(names):
    for name in names:
        extra = Path('oracle',name+'.rs').read_text()
        if name == 'lib':
            inputs = (src.parent/'tests/ibc_fuzz.rs').read_text()
            extra += 'use ibex_bc::{Opcode, LineEntry, format::{FuncBuild, ModuleBuilder}};\n'
            extra += inputs[inputs.index('fn function(name_str'):inputs.index('/// Each artifact loads')]
        with (src/(name+'.rs')).open("a") as f:
            print('#[cfg(test)] mod harvest {',extra,'}',file=f)


def change(stem, edits):
    path = src/(stem+'.rs')
    code = path.read_text()
    for old,new in edits:
        assert old in code,old
        code = code.replace(old,new)
    path.write_text(code)


def engine():
    replace_bodies('actor')
    replace_bodies('lib')
    change('lib',[('(self.config.max_stack_bytes / 256).clamp(8, 4_096)',
                   'k::ibx_frames(self.config.max_stack_bytes as u64).unwrap() as usize')])
    with (src/'lib.rs').open('a') as f:
        print(Path("oracle/adapter/message.rs").read_text(),file=f)
    change('actor', [('''    now_ms: i64,
    next_timer_id: u64,
    timers: BTreeMap<u64, ScheduledTimer>,''','''    clock: [u64; 6],
    slots: Vec<u64>,
    labels: Vec<Option<String>>,'''),
                     ('''            now_ms: 0,
            next_timer_id: 1,
            timers: BTreeMap::new(),''','''            clock: [0,1,0,match mode {
                ExecutionMode::StatefulActor=>0, ExecutionMode::DrivenVerify=>1,
                ExecutionMode::StatelessCall=>2, ExecutionMode::BuildBake=>3
            },0,account_partition_epoch],
            slots: Vec::new(),
            labels: Vec::new(),'''),
                     ('if self.state != ActorState::Running {',
                      'let gate=crate::k::ibx_can_turn(&self.clock,epoch).unwrap(); if gate==1 {'),
                     ('if epoch != self.account_partition_epoch {','if gate==2 {')])
