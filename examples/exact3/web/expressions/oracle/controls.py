"""Run an unmodified reference plus generated comparisons in a scratch crate."""
import json, os, re, subprocess
from pathlib import Path

def controls(work,tree,run,stage,quick=False):
    from inject import generate
    if not quick: generate(tree/'web/src')
    joined=work/'webjoin'
    # Make a skipped binding appear to return success without writing any bytes.
    # The assertion in the Rust comparison must reject that lie independently.
    source=(joined/'webjoined.rs').read_text()
    def inject(m):
        return m[0]+'\n    if super::bypass("'+m[1]+'") { return Ok(Default::default()); }'
    source=re.sub(r'(?m)^pub fn (web_\w+)\([^\n]+\{',inject,source)
    source+="""
fn bypass(name:&str)->bool {
    static SKIP:std::sync::OnceLock<String>=std::sync::OnceLock::new();
    if SKIP.get_or_init(||std::env::var("EXPR_SKIP").unwrap_or_default())!=name{return false;}
    eprintln!("SKIPPED {name}");
    true
}
"""
    path=work/'skippable.rs'
    path.write_text(source)
    env=dict(os.environ,BINDINGS=str(path),EXPR_LIB=str(joined),EXPR_COUNTS=str(work/'generated.json'),
             EXPR_VECTORS=str(work/'vectors.tsv'))
    run(stage,'rustc','--edition=2021','--crate-type=rlib','--crate-name','expr_k','-O',
        '-L','native='+str(joined),'-l','static=webjoined','oracle/adapter/lib.rs','-o',joined/'libexpr_k.rlib',env=env)
    if quick:
        run(stage,'python3','-B','oracle/quick.py','controls',env=env)
        executable=tree/'harvest'
    else:
        build=tree/'web/build.rs'
        build.write_text(build.read_text().replace('fn main() {','''fn main() {
        println!("cargo:rustc-link-search={}",env!("EXPR_LIB"));
        println!("cargo:rerun-if-changed={}/libexpr_k.rlib",env!("EXPR_LIB"));'''))
        with (tree/'web/src/lib.rs').open('a') as f: f.write('\nextern crate expr_k;\n')
        artifacts=run(stage,'cargo','test','--offline','--locked','--manifest-path',tree/'Cargo.toml','-p',
                      'exact-static-web','--lib','--no-run','--message-format=json-render-diagnostics',env=env)
        executable,=[d['executable'] for d in map(json.loads,artifacts.splitlines())
                     if d.get('executable') and d['target']['name']=='exact_static_web' and d['profile']['test']]
    ran=run(stage,executable,'web_expressions_',env=env)
    assert all(t+' ... ok' in ran for t in ['web_expressions_generated','web_expressions_harvest','web_expressions_controls']),ran
    stats=json.loads((work/'generated.json').read_text())
    assert min(stats['counts'].values())>=1_000_000
    stage['generated']=stats
    print(stats,flush=True)
    from join import files
    exports={fn for name in files for fn in re.findall(r'(?m)^@export_abi\s+pub fn (web_\w+)\(',Path(name+'.lsrk').read_text())}
    checked=sorted(exports | {'web_edits_invalid','web_lower_definitions'})
    assert exports and all('super::bypass("'+fn+'")' in source for fn in checked)
    stage['bypass_rejected']=[]
    for name in checked:
        result=run(stage,executable,'web_expressions_controls',env=dict(env,EXPR_SKIP=name),reject=True)
        if 'SKIPPED '+name not in result or 'test result: FAILED' not in result:
            raise RuntimeError(f'Unverified skip {name}: {result[-500:]}')
        stage['bypass_rejected'].append(name)
    print('Rejected adapter bypasses',len(checked),flush=True)
