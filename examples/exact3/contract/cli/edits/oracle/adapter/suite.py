"""Each run uses a disposable workspace so Rust sources and tests stay pinned."""
import os, re, shutil
from group_runner import repo, work, oracle, run, evidence, failures
from pathlib import Path

tree=work/'tree'
src=tree/'contract/cli/src'
adapter=oracle/'adapter'
helper=repo.parent/'oracle/adapter'
fixtures=work.parent/'edits-fixtures'

def replace(file,start,end,body):
    p=src/file
    text=p.read_text()
    a=text.index(start)
    b=text.index(end,a)
    p.write_text(text[:a]+(adapter/body).read_text()+'\n'+text[b:])

def install(modules):
    (work/'link.rs').write_text(''.join(f'#[path="abi/{m}.rs"] pub mod {m};\n' for m in modules))
    args=['rustc','--edition=2024','--crate-name','cli_k','--crate-type','rlib','-O','link.rs','-L','native=.']
    for m in modules:
        args+=['-l','static='+m]
    run(3,'link',args)
    replace('edits.rs','pub fn span_byte_range','/// Unambiguous','span.rs')

    if 'styles' in modules:
        from adapter import styles
        styles.install(src,replace)
    if 'css' in modules:
        shutil.copyfile(adapter/'css.rs',src/'migrate_styles/css.rs')
    if 'replacements' in modules:
        p=src/'edits.rs'
        p.write_text(p.read_text().replace('use sha2::{Digest, Sha256};',''))
        replace('edits.rs','pub fn sha256_revision','/// Convert a 1-based','sha.rs')
        replace('edits.rs','    pub fn error_count','    /// Serialize to JSON','count.rs')
        replace('edits.rs','    pub fn as_str','\n}\n','label.rs')
        replace('edits.rs','pub(crate) fn apply_replacements','/// Run','replacements.rs')
    shutil.copyfile(adapter/'slate_legacy.rs',src/'edits/slate_legacy.rs')
    for module in ('formatting','migrate'):
        shutil.copyfile(adapter/(module+'.rs'),src/(module+'.rs'))

def suite(mode,modules):
    fixtures.mkdir(exist_ok=True)
    env=dict(CARGO_PROFILE_TEST_OPT_LEVEL='1',CARGO_TARGET_DIR=str(tree/'target'),TMPDIR=str(fixtures))
    if mode=='stock':
        run(3,'stock_copy',['python3',helper/'integrate.py','stock','edits'])
        for name in ['edits.rs','edits/slate_legacy.rs','formatting.rs','migrate.rs','migrate_styles.rs','migrate_styles/css.rs']:
            (src/name).touch()
    else:
        install(modules)
        env.update(RUSTC_WRAPPER=str(helper/'compiler.py'),CLI_WORK=str(work),
                   RUSTDOCFLAGS=f'-L dependency={work} --extern cli_k={work}/libcli_k.rlib')
    cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p','contract','-p','exact-agent-mcp','--','--test-threads=2']
    log=run(3,mode,cmd,cwd=tree,exits=(0,101),**env)
    return summarize(log)

def summarize(log):
    groups=re.split(r'^ +Running unittests src/lib.rs \(.*exact[-_]agent[-_]mcp',log,maxsplit=1,flags=re.M)
    assert len(groups)==2,log[-1200:]
    entry=evidence['rungs']['3'][-1]
    for name,part in zip(['contract','exact-agent-mcp'],groups):
        rows=re.findall(r'^test (\S+) \.\.\. (ok|FAILED|ignored)',part,re.M)
        assert rows
        entry[name]={s:sum(x==s for _,x in rows) for s in ('ok','ignored','FAILED')}
        entry[name]['failed_names']=sorted(n for n,x in rows if x=='FAILED')
        print(name,entry[name]['ok'],entry[name]['FAILED'])
    entry['assigned']=re.findall(r'^test ((?:button_migration|diagnostic_edits|migrate|recovery|repair_keeps)::\S+) \.\.\. (\S+)',groups[0],re.M)
    return entry
