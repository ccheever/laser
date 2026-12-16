"""Observe entries to K bodies in a separate adapter replay.

Only scratch copies of the C backend output get entry counters. Keep the
ordinary integration run and compare its result independently.
"""
from pathlib import Path
import os, re, subprocess, shlex


# Count key comparisons only in the separate traced run. The scale
# driver is single-threaded and invokes frame then locality at each size.
counter = r"""
#include <stdio.h>
#include <stdlib.h>
#include <stdatomic.h>
static _Thread_local unsigned long long ca_probes;
static void report_probes(void) {
    fprintf(stderr, "KEY-COMPARISONS %llu\n", ca_probes);
    ca_probes = 0;
}
static void begin_probes(void) {
    if (!getenv("CA_SCALE_TRACE")) return;
    static _Thread_local int started;
    if (started) report_probes();
    else if (atexit(report_probes)) abort();
    started = 1;
}
"""

def observe(work, stock, scale):
    src = (work/'adapter/adapter.c').read_text()
    names = set(re.findall(r'fn (ca_\w+)\(', (work/'ca.lsrk').read_text()))
    found = set()
    def insert(match):
        name = match[1]
        if name not in names:
            return match[0]
        found.add(name)
        probe = ''
        if name=='ca_run': probe=' begin_probes();'
        if name in ('ca_before','ca_same'): probe=' ++ca_probes;'
        return match[0]+probe+('''\n    static atomic_flag traced = ATOMIC_FLAG_INIT;
    if (!atomic_flag_test_and_set(&traced)) fprintf(stderr, "K-ENTRY %s\\n");''' % name)
    text = re.sub(r'(?m)^(?:static )?uint32_t laser_(ca_\w+)\([^\n]*\) \{', insert, src)
    assert found == names, names-found
    (work/'trace.c').write_text(counter+text)
    cc = shlex.split(os.environ.get('CC', 'cc'))
    subprocess.run([*cc,'-std=c11','-O0','-ffp-contract=off','-Iadapter','-c','trace.c','-o','trace.o'],cwd=work,check=True)
    subprocess.run([os.environ.get('AR','ar'),'rcs','libca_trace.a','trace.o'],cwd=work,check=True)
    build = work/'integration'
    linker = build/'contract/analyze/build.rs'
    original = linker.read_text()
    seen=set()
    try:
        linker.write_text(original.replace('static=ca_adapter','static=ca_trace'))
        for args in [['test','-p','contract-analyze','-p','contract-lower'],['run','-p','ca-oracle']]:
            result=subprocess.run(['cargo',*args,'--offline','--locked'],cwd=build,capture_output=True,text=True)
            (work/('trace-'+args[0]+'.log')).write_text(result.stderr+result.stdout)
            result.check_returncode()
            if args[0]=='run': assert result.stdout==stock
            seen.update(re.findall('K-ENTRY (ca_\\w+)',result.stderr))
        result=subprocess.run(['cargo','run','--offline','--locked','-p','ca-oracle','--','--scale'],
                              cwd=build,env=dict(os.environ,CA_SCALE_TRACE='1'),capture_output=True,text=True)
        (work/'trace-scale.log').write_text(result.stderr+result.stdout)
        result.check_returncode()
        assert result.stdout==scale
        counts=list(map(int,re.findall(r'KEY-COMPARISONS (\d+)',result.stderr)))
        sizes=[int(line.split()[0]) for line in scale.splitlines()]
        assert len(counts)==2*len(sizes)
        probes=[]
        for n,frame,locality in zip(sizes,counts[::2],counts[1::2]):
            # At most two comparisons per binary search step for each
            # allowed key. Locality compares the two sorted sets in order.
            assert 0<frame<=2*n*n.bit_length() and 0<locality<=2*n, (n,frame,locality)
            probes.append(dict(slots=n,frame=frame,locality=locality))
    finally:
        linker.write_text(original)
    return dict(total=len(names),entered=len(seen),unreached=sorted(names-seen),key_comparisons=probes)

def skip_check(work, stock):
    """Poison each entry's K answer, then seed an answer-discarding adapter.

    The ordinary adapter must distinguish clean and poisoned K. A mutant
    that still calls K but substitutes the reference bytes must fail this
    dependency check, even though both of its comparisons match Rust.
    """
    import json
    tree=work/'integration'
    src=tree/'contract/analyze/src'
    lib=src/'lib.rs'
    probe=src/'entry_probe.rs'
    reference=work/'entry-stock.txt'
    reference.write_text(stock)
    here=Path(__file__).resolve().parent
    files={src/name: (src/name).read_text() for name in ('lib.rs','footprint.rs','suggestions.rs')}
    names=[]
    def mark(m):
        name=m[1]
        assert name not in names
        names.append(name)
        return m[0]+f'\n    let _entry=crate::entry_probe::enter("{name}");'
    instrumented={}
    for path, source in files.items():
        api=(here/'adapter'/path.name).read_text()
        assert source.startswith(api)
        marked=re.sub(r'(?m)^[ \t]*(?:pub fn |fn (?=fmt\())(\w+)\([^{}]*?\{',mark,api)
        instrumented[path]=marked+source[len(api):]
    header='fn run(op: u32, doc: &Doc) -> Vec<u8> {'
    finish='d.truncate(result as usize);'
    body=instrumented[lib]
    assert body.count(header)==body.count(finish)==1
    instrumented[lib]='pub mod entry_probe;\n'+body.replace(header,header+'''
    if std::env::var("CA_BYPASS").ok().and_then(|v|v.parse::<u32>().ok()) == Some(op) {
        eprintln!("SKIPPED K {op}");
        return vec![]
    }
''').replace(finish,finish+'\n        entry_probe::control(op, &doc.data, &mut d);')
    env={k:v for k,v in os.environ.items() if not k.startswith('CA_')}
    # Share the driver library across separately linked entry controls.
    # Each executable hardcodes the one entry whose result it replaces.
    manifest=tree/'oracle/Cargo.toml'
    driver=tree/'oracle/main.rs'
    saved={p:p.read_text() for p in (manifest,driver)}
    def build():
        targets={name:'probe_'+(name or 'baseline') for name in ['']+names}
        specs='[lib]\npath="main.rs"\n'
        for entry,target in targets.items():
            unit=work/(target+'.rs')
            unit.write_text(f'fn main() {{ ca_oracle::main("{entry}") }}\n')
            specs+=f'[[bin]]\nname="{target}"\npath="../../{unit.name}"\n'
        orig=saved[manifest]
        manifest.write_text(orig[:orig.index('[[bin]]')]+specs+orig[orig.index('[dependencies]'):])
        driver.write_text(saved[driver].replace('fn main() {', """pub fn main(entry: &'static str) {
    ca::entry_probe::SELECTED.set(entry).unwrap();"""))
        result=subprocess.run(['cargo','build','--bins','--locked','--offline','--message-format=json','-p','ca-oracle'],
                              cwd=tree,env=env,text=True,capture_output=True)
        (work/'entry-build.log').write_text(result.stdout+result.stderr)
        result.check_returncode()
        binaries={m['target']['name']:m['executable'] for m in map(json.loads,result.stdout.splitlines())
                  if m.get('executable')}
        return {name:binaries[target] for name,target in targets.items()}
    def run(binary, **options):
        result=subprocess.run([binary,'--entry-docs'],cwd=tree,env=dict(env,CA_REFERENCE=str(reference),**options),
                              text=True,capture_output=True)
        return result.returncode==0 and result.stdout==stock, result.stderr
    # Record the actual adapter arguments just before analysis. Corrupt
    # each projection at the generated ABI boundary, below any Rust caller.
    # A discarded answer leaves these arguments unchanged and fails here.
    generated=src/'generated.rs'
    saved[generated]=generated.read_text()
    implementation=saved[generated]
    selectors=['0','1','2','3','4','span','scope']
    for operation,selector,poison in [
        ('cp_scope','"scope".to_owned()','out_ret=0;'),
        ('cp_intern','"span".to_owned()','out_ret=0;'),
        ('cp_project','mode.to_string()', 'dst[0]=63; out_ret=1;'),
    ]:
        start=implementation.index('pub fn '+operation+'(')
        pos=implementation.index('    Ok(out_ret)',start)
        implementation=implementation[:pos]+f"""
    if let Ok(request)=std::env::var("CA_ALTER") {{
        if request=={selector} && out_ret!=u32::MAX {{
            eprintln!("ALTER {{request}}");
            {poison}
        }}
    }}
"""+implementation[pos:]
    instrumented[generated]=implementation
    instrumented[lib]=instrumented[lib].replace(header,header+"""
    if let Some(path)=std::env::var_os("CA_DOCS") {
        use std::io::Write;
        let mut f=std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
        f.write_all(&op.to_le_bytes()).unwrap();
        f.write_all(&doc.data).unwrap();
    }
""")
    refused=[]
    rejected=[]
    assert names and not probe.exists()
    try:
        probe.write_bytes((here/'entry_probe.rs').read_bytes())
        for path,source in instrumented.items(): path.write_text(source)
        binaries=build()
        binary=binaries['']
        clean=work/'projection-clean'
        clean.unlink(missing_ok=True)
        assert run(binary,CA_DOCS=str(clean))[0]
        assert clean.stat().st_size>0
        for selector in selectors:
            altered=work/('projection-altered-'+selector)
            altered.unlink(missing_ok=True)
            matches,log=run(binary,CA_DOCS=str(altered),CA_ALTER=selector)
            assert 'ALTER '+selector+'\n' in log,selector
            assert not matches or altered.read_bytes()!=clean.read_bytes(),selector
        for op in sorted({int(line.split(':',1)[0]) for line in stock.splitlines()}):
            matches,log=run(binary,CA_BYPASS=str(op))
            assert f'SKIPPED K {op}\n' in log and not matches,op
            refused.append(op)
        for name in names:
            binary=binaries[name]
            for mutant in (False,True):
                options={'CA_RETURN_STOCK':'1'} if mutant else {}
                clean,log=run(binary,**options)
                assert clean and (not mutant or f'RUST {name}\n' in log),(name,log[-500:])
                poisoned,log=run(binary,CA_POISON='1',**options)
                assert f'POISON {name}\n' in log,name
                if mutant: assert f'RUST {name}\n' in log,name
                depends_on_k=clean and not poisoned
                assert depends_on_k != mutant,(name,mutant,log[-500:])
            rejected.append(name)
            print('refused discard of K result in',name,flush=True)
    finally:
        for path,source in {**files,**saved}.items(): path.write_text(source)
        probe.unlink(missing_ok=True)
    return refused,dict(projections=selectors,entries=len(names), refused=len(rejected), names=rejected)
