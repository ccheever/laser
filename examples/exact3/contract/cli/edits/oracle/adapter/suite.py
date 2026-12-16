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

def link(modules):
    (work/'link.rs').write_text(''.join(f'#[path="abi/{m}.rs"] pub mod {m};\n' for m in modules))
    args=['rustc','--edition=2024','--crate-name','cli_k','--crate-type','rlib','-O','link.rs','-L','native=.']
    for m in modules:
        args+=['-l','static='+m]
    run(3,'link',args)

def install(modules):
    replace('edits.rs','pub fn span_byte_range','/// Unambiguous','span.rs')

    if 'calls' in modules:
        replace('edits.rs','    // 1. ','    // 2. ','calls.rs')
        p=src/'edits.rs'
        text=p.read_text()
        for a,b in [('    // 3. ','    // 4. '),('    // 8. ','    // 8b. '),
                    ('fn find_matching_paren(','fn find_nested_optional('),
                    ('fn insert_virtualized_attr(','fn parse_refinement_bounds(')]:
            start=text.index(a)
            text=text[:start]+text[text.index(b,start):]
        p.write_text(text)
    if 'renames' in modules:
        replace('edits.rs','    // 4. ','    if error.id == "lower-level-without-heading"', 'renames.rs')
        p=src/'edits.rs'
        text=p.read_text()
        for a,b in [('/// Unambiguous','fn single_edit_fix('),('fn find_nested_optional(','fn needs_argument_comma(')]:
            start=text.index(a)
            text=text[:start]+text[text.index(b,start):]
        p.write_text(text)
    if 'wire' in modules:
        replace('edits.rs','impl DiagnosticFix {','/// One diagnostic','wire.rs')
        replace('edits.rs','pub fn hole_info_json','/// Multi-file check report','hole.rs')
        replace('edits.rs','    /// Serialize to JSON for `contract check','/// Compute `"sha256', 'report.rs')
    if 'suggest' in modules:
        p=src/'edits.rs'
        text=p.read_text()
        for a,b in [('    if error.id == "lower-level-without-heading"', '    // 8b. '),
                    ('fn ident_at(', 'fn extract_backticked_after('),
                    ('/// Extract all backticked missing arm names','/// When a symbol is unresolved')]:
            start=text.index(a)
            text=text[:start]+text[text.index(b,start):]
        p.write_text(text)
        replace('edits.rs','    // 9. ','/// Compute a `MachineApplicable` fix', 'suggest.rs')
    if 'machine' in modules:
        replace('edits.rs','pub fn apply_machine_fixes','/// Apply disjoint','machine.rs')
        replace('edits.rs','pub fn check_and_fix_path','/// Helper used','recheck.rs')
    if 'sibling' in modules:
        p=src/'edits.rs'
        text=p.read_text().split('fn extract_backticked_after(')[0]+(adapter/'sibling.rs').read_text()
        a=text.index('    // 2. Other retired')
        end=text.index((adapter/'renames.rs').read_text(),a)
        p.write_text(text[:a]+(adapter/'retired.rs').read_text()+text[end:])
    if 'report' in modules:
        replace('edits.rs','fn use_fix_to_diagnostic_fix(', '/// Multi-file check entrypoint','diff.rs')
        replace('edits.rs','    if compiled.is_ok()', '    if let Some(prev) = prev_canon', 'assemble.rs')
        p=src/'edits.rs'
        p.write_text(p.read_text().replace('    let mut files = BTreeMap::new();\n    files.insert(display.clone(), src.to_string());',''))
    if 'editor' in modules:
        assert {'styles','order','css','location','wire'}<=set(modules)
        imports='use contract_syntax::{Attr,Expr,File,Node,Span,SyntaxError,TemplatePart};\n'
        (src/'migrate_styles.rs').write_text(imports+'\n'.join((adapter/x).read_text()
            for x in ('styles.rs','inline.rs','location.rs')))
        # No Rust CSS module is reachable from the installed editor.
        (src/'migrate_styles/css.rs').write_text('// Inlined by K editor.lsrk.\n')
    if 'replacements' in modules:
        p=src/'edits.rs'
        p.write_text(p.read_text().replace('use sha2::{Digest, Sha256};',''))
        replace('edits.rs','pub fn sha256_revision','/// Convert a 1-based','sha.rs')
        replace('edits.rs','    pub fn error_count','    /// Serialize this check report','count.rs')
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
        from adapter import guard
        guard.check()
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

def compare(modules):
    from group_runner import rust,clean
    from collections import Counter
    stock=suite('stock',modules)
    adapted=suite('adapted',modules)
    expected=[]
    for name in ['button_migration','diagnostic_edits','migrate','recovery','repair_keeps']:
        path=Path('contract/cli/tests/it')/(name+'.rs')
        assert (tree/path).read_bytes()==(rust/path).read_bytes()
        cases=re.findall(r'^#\[test\]\s*fn (\w+)\(', (rust/path).read_text(),re.M)
        assert cases
        expected.extend(name+'::'+case for case in cases)
    for entry in [stock,adapted]:
        assert sorted(n for n,_ in entry['assigned'])==sorted(expected)
        log=(work/(entry['name']+'.log')).read_text()
        entry['summary']=re.findall(r'^test result: .*',log,re.M)
        entry['assigned_errors']=[clean(t.split('\n\n---- ',1)[0].split('\n\nfailures:',1)[0])[:1600]
            for n,result in entry['assigned'] if result=='FAILED'
            for t in [log.split('---- '+n+' stdout ----\n',1)[1]]]
        assert entry['exact-agent-mcp']['ok'] and not entry['exact-agent-mcp']['FAILED']
        assert entry['contract']['FAILED'] or entry['exit']==0
    differences={}
    for package in ('contract','exact-agent-mcp'):
        before=stock[package]
        after=adapted[package]
        assert before['ok']+before['FAILED']==after['ok']+after['FAILED']
        assert before['ignored']==after['ignored']
        extra=Counter(after['failed_names'])-Counter(before['failed_names'])
        if extra: differences[package]=list(extra.elements())
    evidence['integration']={'rung3_passed':stock['exit']==adapted['exit']==0,
                             'additional_failures':differences,'assigned_count':len(expected)}
    if differences: failures.append('new failures through K: '+str(differences))
