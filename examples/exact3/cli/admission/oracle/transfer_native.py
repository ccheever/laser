"""Build the admission dependency closure and exercise its Rust transfer ABI."""
import json, os, re
from pathlib import Path
import modules, streams

def select(joined, folder):
    # Follow the lead's module_schema.select convention. Preserve source
    # order, original function bodies and imports of all reachable records.
    names=re.compile(r'^(?:@export_abi\n)?(?:pub )?(?:fn|const|record|sum|owner) (\w+)',re.M)
    matches=list(names.finditer(joined))
    definitions={m[1]:joined[m.start():matches[i+1].start() if i+1<len(matches) else None]
                 for i,m in enumerate(matches)}
    assert len(definitions)==len(matches)
    wanted={'cli_overlay_put','cli_cx_key_step','cli_compile_session_new'}
    for filename in (folder/'join.list').read_text().splitlines():
        wanted.update(names.findall((folder/filename).read_text()))
    assert wanted<=definitions.keys(),wanted-definitions.keys()
    todo=list(wanted)
    while todo:
        words=set(re.findall(r'\b\w+\b',definitions[todo.pop()]))
        todo.extend((words & definitions.keys())-wanted)
        wanted.update(words)
    headers=[]
    for module,symbols in re.findall('^from "([^"]+)" import (.+)',joined,re.M):
        used=[s for s in symbols.split(', ') if s in wanted]
        if used:
            # Imported operations may expose named return types.
            if module.startswith('admission_'): used=symbols.split(', ')
            headers.append(f'from "{module}" import '+', '.join(used))
    return '\n'.join(headers+[s for n,s in definitions.items() if n in wanted])+'\n'

def exercise(run,oracle,w):
    # Only serde and serde_json are needed by the two pure Rust oracles.
    # Reuse Cargo artifacts from this lane's pinned release build.
    paths=set()
    libs={}
    log=os.getenv('XCLI_CARGO_LOG')
    raw=Path(log).read_text() if log else run.run('cargo','build','--offline','--locked',
        '--release','-p','exact-cli','--lib','--message-format=json',cwd=run.tree)
    for line in raw.splitlines():
        entry=json.loads(line)
        if entry['reason']!='compiler-artifact': continue
        for file in entry['filenames']:
            if not file.endswith(('.rlib','.dylib','.so')): continue
            paths.add(Path(file).parent)
            if entry['profile']['opt_level']=='3': libs[entry['target']['name']]=file
    flags=['--edition=2021','-O','-Cpanic=abort']
    for path in sorted(paths): flags.extend(['-L',str(path)])
    for name in ('serde','serde_json'): flags.extend(['--extern',name+'='+libs[name]])
    (w/'flags').write_text('\n'.join(flags)+'\n')
    os.environ['XCLI_BINDINGS']=str(w/'abi/manual.rs')
    parse=Path('parse/oracle/adapter/parse.rs').read_text()
    (w/'parse.rs').write_text(parse[parse.index('pub(crate) struct Reader'):parse.index('    fn fix(')]+'}\n')
    streams.generated(run,oracle,w)
    modules.generated(run,oracle,w)
    edits(run,oracle,w)
    controls(run,oracle,w)

def edits(run,oracle,w):
    def item(src,decl):
        start=src.index(decl)
        return src[start:src.index('\n}',start)+2]+'\n'
    src=run.tree/'cli/src/ops'
    contract=(run.tree/'contract/cli/src/edits.rs').read_text()
    diag=(run.tree/'diag/src/lib.rs').read_text()
    def types(text,names):
        return ''.join(('#[derive(Clone,Copy,Debug,PartialEq,Eq)]\n' if name=='enum FixApplicability'
                        else '#[derive(Clone,Debug,PartialEq,Eq)]\n')+item(text,'pub '+name+' {') for name in names)
    base='mod contract {\n'+types(contract,['enum FixApplicability','struct TextReplacement',
                                             'struct FileReplacement','struct DiagnosticFix'])+'}\n'
    base+=types(diag,['enum Applicability','struct Fix','enum Action','struct FileEdit','struct Replacement'])
    start=diag.index('    pub fn edit(')
    base+='impl Fix {\n'+diag[start:diag.index('\n    }',start)+6]+'\n}\n'
    base+='mod stock { use super::*;\n'+item((src/'check_admit.rs').read_text(),'pub(super) fn rel_display(')
    base+='pub(super) '+item((src/'check.rs').read_text(),'fn to_diag_fix(')+'}\n'
    base+='mod client { use super::*;\n'+item((oracle/'adapter/paths.rs').read_text(),'pub(super) fn rel_display(')
    base+=(oracle/'adapter/loan.rs').read_text()+'\n'
    client=(oracle/'adapter/edits.rs').read_text()
    call='let n = k::xcli_diagnostic_edit(row, &b.0, &mut dst).unwrap();'
    assert client.count(call)==1
    fake='dst[..3].copy_from_slice(&[row.title.into(),row.applicability.into(),0]); let n=3;'
    (w/'transfer_edits.rs').write_text((oracle/'transfer_edits.rs').read_text())
    for kind,body in [('normal',call),('skip',fake),('replace',call+fake)]:
        (w/'edit_types.rs').write_text(base+'pub(super) '+client.replace(call,body)+'\n}\n')
        run.link(w/'transfer_edits.rs','edits','-L','.','-lstatic=manual')
        output=run.run(w/'edits',reject=kind!='normal')
        if kind=='normal':
            assert int(output)==1000000
            run.report['diagnostic_edits']=int(output)
        else:
            assert 'edit mismatch' in output,output
            run.report.setdefault('edit_controls',[]).append(kind)
        print('Edits',kind,'passed',flush=True)

def controls(run,oracle,w):
    def snippet(file,start,end):
        src=(oracle/'adapter'/file).read_text()
        a=src.index(start)
        return src[a:src.index(end,a)]
    fmt=snippet('fmt.rs','let row = match &result','match info[0] {')
    receipt=snippet('module.rs','let links: Vec<_>','assert_eq!(action as usize')
    manifest=snippet('module.rs','fn syntax_error','fn manifest(')
    buffers=snippet('overlays.rs','let count = Reader','let mut table = Overlays')
    def substitute(src,name,key,alt):
        pat=r'(?m)^ *let '+name+r' = (k::.*?);$'
        value=re.search(pat,src)[1]
        return re.sub(pat,f'let {name}=if {key}==1 {{ {alt} }} else {{ {value} }};\n'
                          f'let {name}=if {key}==2 {{ {alt} }} else {{ {name} }};',src)
    manifest=manifest.replace('operation: u32)', 'operation: u32, syntax:u32, mapping:u32)')
    manifest=substitute(substitute(manifest,'n','syntax','0'),'reply','mapping','1')
    receipt=substitute(receipt,'action','fault','1')
    def mutate(src,replacement):
        line=next(line for line in src.splitlines() if 'assert!(k::' in line)
        return src.replace(line,'if fault!=1 { '+line+' } if fault!=0 { '+replacement+' }')
    fmt=mutate(fmt,'info[0]=2; info[5..].fill(0);')
    buffers=mutate(buffers,'rows.fill(k::XcliBuffer{path:4,source:18});')
    (w/'calls.rs').write_text(manifest+'''
fn publication(name:&str,receipt:Option<&str>,value:&Value,fault:u32)->u32 {
    let mut b=Loan::new();
'''+receipt+'''action }
fn resume(result:Result<String,Provider>,fault:u32)->[u32;9] {
    let mut info=[1,1,1,1,1,0,0,0,0];
    let mut b=Loan::new();
'''+fmt+'''info }
fn buffers(dst:Vec<u8>,fault:u32)->Vec<(String,String)> {
'''+buffers+'''rows.iter().map(|r|(Reader(&dst[r.path as usize..]).text(),Reader(&dst[r.source as usize..]).text())).collect() }
''')
    (w/'loan.rs').write_bytes((oracle/'adapter/loan.rs').read_bytes())
    (w/'transfer_calls.rs').write_bytes((oracle/'transfer_calls.rs').read_bytes())
    run.link(w/'transfer_calls.rs','calls','-L','.','-lstatic=manual')
    assert int(run.run(w/'calls'))==1000000
    run.report['format_completions']=1000000
    for key in ('buffer','syntax','manifest','receipt','fmt'):
        for fault in (1,2):
            output=run.run(w/'calls',key,str(fault),reject=True)
            assert output.strip()=='different '+key,output
        run.report.setdefault('adapter_controls',{})[key]=['skip','replace']
        print('Controls',key,'passed',flush=True)
