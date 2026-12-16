"""Check the CLI transfer with each DTCG adapter binding omitted."""
from pathlib import Path
import re
import runpy

local = Path("dtcg/oracle")
observe = runpy.run_path("themes/oracle/guards.py")["observe"]


def build(c, folder, linked):
    probe = Path("shared/oracle/transfer.rs").read_text()
    # The same document exercises the planner with and without metering.
    # A skipped graph traversal can leave the result intact but miss work.
    source = probe[:probe.rindex("}")] + """
    let (result,spent)=import::measure_work(import::WORK_LIMIT,||
        dtcg::import_with(&files,"ui",&f.design,&vocabulary));
    println!("{:?}",(result,spent));
}
"""
    c.write(folder/"forma/examples/dtcg_guards.rs",source)
    env = {"FORMA_ABI":str(c.abi)} if linked else {}
    c.cargo(folder,"build","-p","exact-forma","--example","dtcg_guards",env=env)
    root = c.target_dir/"integrated" if linked else c.target_dir
    return root/"release/examples/dtcg_guards"


def compare(c, stock):
    expected = observe(build(c,stock,False))
    target = c.work/"integrated"
    bindings = target/"laser-forma/src/lib.rs"
    original = changed = bindings.read_text()
    adapter = "\n".join((local/"adapter"/(name+".rs")).read_text()
                       for name in ("kinds","pen","plan","read"))
    names = sorted(set(re.findall(r"(?:laser_forma|k)::(forma_\w+)\(",adapter)))
    assert len(names)==12, names
    for name in names:
        hook = '    if std::env::var("FORMA_SKIP").as_deref()==Ok("'+name+'"){return Ok(Default::default())}\n'
        changed, n = re.subn(r"(?m)^pub fn "+name+r"\(.*\{\n",lambda m:m[0]+hook,changed)
        assert n==1, name
    # Leave the wire type and length intact. Change a value or its count.
    replacements = {
        "choices": 'if let Some(i)=dst[..out_ret as usize].windows(4).position(|x|x==b"12px"){dst[i+1]=b\'3\'}',
        "report": 'if out_ret>=12 {dst[4]^=1}',
    }
    for key, code in replacements.items():
        pos = changed.index("    Ok(out_ret)",changed.index("pub fn forma_dtcg_"+key+"("))
        hook = '    if out_ret!=u32::MAX && std::env::var("FORMA_SKIP").as_deref()==Ok("alter_'+key+'"){'+code+'}\n'
        changed = changed[:pos]+hook+changed[pos:]
    c.write(bindings,changed)
    try:
        exe = build(c,target,True)
        control = observe(exe)
        assert control==expected, (expected[-240:],control[-240:])
        effects = {}
        for key in names+["alter_"+name for name in replacements]:
            answer = observe(exe,key)
            if answer!=control:
                effects[key]="panic" if answer is None else "output"
        assert len(effects)==len(names)+len(replacements), (names,effects)
        c.stage["skipped_bindings"]={key:effects[key] for key in names}
        c.stage["changed_dtcg_replies"]={key:effects["alter_"+key] for key in replacements}
    finally:
        c.write(bindings,original)
