import json, re, shutil, sys
from pathlib import Path
from group_runner import evidence, run, repo, oracle, rust, work

def compile_oracle():
    run(2,'cargo',['cargo','test','--offline','--locked','-p','contract','--test','it',
                   '--no-run','--message-format=json'],cwd=rust)
    files=[Path(f) for l in (work/'cargo.log').read_text().splitlines() if l.startswith('{')
           for f in json.loads(l).get('filenames',[]) if f.endswith(('.rlib','.so','.dylib'))]
    root=rust/'contract/cli/src/sources'
    shutil.copyfile(root/'refused.rs',work/'refused.rs')
    shutil.copyfile(oracle/'recovery.rs',work/'recovery.rs')
    (work/'forward.rs').write_text((root/'refused.rs').read_text().split('impl Refused')[0]+
        (oracle/'adapter/refused.rs').read_text().replace('use cli_k','use crate::cli_k'))
    names=re.findall('base_compare\\(a: name, b: b"(\\w+)"',(work/'imports.lsrk').read_text())
    (work/'idioms.txt').write_text('\n'.join(names)+'\n')
    args=['--edition=2024','-O','recovery.rs','-o','recovery','-L','native=.','-l','static=imports']
    for lib in ('contract','contract_syntax'):
        path=next(f for f in files if f.name.startswith('lib'+lib+'-') and f.suffix=='.rlib')
        args+=['--extern',lib+'='+str(path)]
    for d in sorted({p.parent for p in files}):
        args+=['-L','dependency='+str(d)]
    (work/'recovery.args').write_text('\n'.join(args)+'\n')
    run(2,'compare_build',['rustc','@recovery.args'])

def literal(s):
    return 'b"'+''.join(chr(b) if 32<=b<=126 and b not in [34,92] else f'\\x{b:02x}' for b in s.encode())+'"'

def observe():
    compile_oracle()
    raw=run(2,'recovery',['./recovery'])
    vectors=oracle/'refused.tsv'
    if '--capture' in sys.argv: vectors.write_text(raw)
    assert raw==vectors.read_text()
    evidence['rungs']['2'][-1]['vectors']=len(raw.splitlines())
    out=[]
    for i,row in enumerate(raw.splitlines()):
        if i%12==0:
            if i: out.append('\treturn true')
            out.append(f'pub fn test_cli_recovery_{i}() -> bool:')
        id,msg,name,kind,m,s,l,ans=row.split('\t')
        out.append(f'\tif cli_refused_hides(id: {literal(id)},msg: {literal(msg)},name: {literal(name)},kind: {literal(kind)},member: {m},bounded: true,source: {s},first: 3,last: 5,error_source: 2,line: {l})!={ans}: return false')
    out.append('\treturn true')
    return '\n'.join(out)+'\n'

def edits():
    source=(rust/'contract/cli/src/sources/uses.rs').read_text()
    item=source[source.index('#[derive(Debug, Clone, PartialEq'):source.index('/// What one file')]
    body=source[source.index('pub(crate) fn apply('):source.index('/// A loader holding')]
    (work/'original.rs').write_text(item+body)
    for p in ['edits.rs','adapter/apply.rs']:
        shutil.copyfile(oracle/p, work/Path(p).name)
    run(2,'edit_build',['rustc','--edition=2024','-O','edits.rs','-L','native=.','-l','static=imports','-o','edits'])
    raw=run(2,'edits',['./edits'])
    path=oracle/'edits.tsv'
    if '--capture' in sys.argv: path.write_text(raw)
    assert raw==path.read_text()
    evidence['rungs']['2'][-1]['vectors']=len(raw.splitlines())
    many=run(2,'random_edits',['./edits','--large'])
    evidence['rungs']['2'][-1]['comparisons']=int(many.split()[0])
    out=[]
    for i,row in enumerate(raw.splitlines()):
        src,text,words,dst=row.split('\t')
        cells=json.loads(words)
        a,b,c=(literal(bytes.fromhex(h).decode()) for h in (src,text,dst))
        out.extend([f'pub fn test_cli_apply_{i}() -> bool:',
                    '\tvar dst: FixedArray[u8,512]=fixed_new()',
                    f'\tvar rows: FixedArray[u32,{max(1,len(cells))}]=fixed_new()'])
        for j,v in enumerate(cells):
            if v: out.append(f'\trows[{j}]={v}')
        out.extend([f'\tlet expect={c}',
                    f'\tlet n=cli_apply_uses(src: {a},text: {b},edits: rows.as_slice().take({len(cells)}),edit dst: dst.as_mut_slice())',
                    '\treturn n==as_i64(expect.len) and dst.as_slice().eq_at(0,expect)'])
    return '\n'.join(out)+'\n'
