from pathlib import Path
import os

def extract(work):
    src=Path(os.environ['RUST_TREE'])/'web/src'
    s=(src/'embed_build.rs').read_text()
    r=(src/'route_embed.rs').read_text()
    css=(src/'sanitize.rs').read_text().split('pub fn escape_inline_style',1)[1].split('\n}',1)[0]
    private=work/'script.rs'
    private.write_text(r[r.index('#[derive'):r.index('/// First-class')]+
                       'mod sanitize { pub fn escape_inline_style'+css+'\n}}\n'+
                       s[s.index('fn unwrap_script'):s.index('/// Bundle')])
    os.environ['PRIVATE_SCRIPT']=str(private)

def literal(s):
    return 'b"'+''.join('\\x%02x'%c for c in bytes.fromhex(s))+'"'

def tests(stage):
    rows=Path('oracle/bodies.tsv').read_text().splitlines()
    stage['body_vectors']=len(rows)
    cases=[]
    for i,line in enumerate(rows):
        kind,*pieces=line.split('\t')
        *args,want=map(literal,pieces)
        if kind[0]=='s':
            call=f'web_publication_script(activation: {args[0]}, shape: {args[1]}, mode: {kind[1]}, edit dst: '
        else:
            call=f'web_fragment_document(root: {args[0]}, scheme: {args[1]}, has_scheme: {str(kind=="f1").lower()}, mode_css: {args[2]}, layout: {args[3]}, html: {args[4]}, edit dst: '
        n=len(pieces[-1])//2
        short=f'\n\tif {call}d.as_mut_slice().take_mut({n-1}))!= -1: return false' if n else ''
        cases.append(f'''
pub fn test_web_publication_body_{i}() -> bool:
	var d: FixedArray[u8, {max(n,1)}]=fixed_new(){short}
	let size={call}d.as_mut_slice().take_mut({n}))
	return size=={n} and d.as_slice().eq_at(0,{want})
''')
    return ''.join(cases)+Path('oracle/misuse.lsrk').read_text()

def modules(work,run,libs,capture):
    src=Path(os.environ['RUST_TREE'])/'web/src'
    s=(src/'embed_build.rs').read_text()
    r=(src/'route_embed.rs').read_text()
    (work/'history.rs').write_text(r[r.index('#[derive'):])
    (work/'bundle.rs').write_text(s[s.index('fn unwrap_script'):s.index('/// Format a')]+s[s.index('/// Bundle'):])
    os.environ.update(PRIVATE_HISTORY=str(work/'history.rs'),PRIVATE_BUNDLE=str(work/'bundle.rs'),
                      HAPTIC_JS=str(src/'press-haptic.js'))
    run('rustc','oracle/modules.rs','--edition=2021',*libs,'-o',work/'modules')
    rows=run(work/'modules')
    if capture:
        Path('oracle/modules.tsv').write_text(rows)
    assert rows==Path('oracle/modules.tsv').read_text()

def bundle_tests(stage):
    cases=[]
    for row in Path('oracle/modules.tsv').read_text().splitlines():
        mode,*pieces=row.split('\t')
        html,shape,activation,css,app_hash,tag,want=map(literal,pieces)
        n=len(pieces[-1])//2
        args=f'html: {html}, shape: {shape}, activation: {activation}, css: {css}, app_hash: {app_hash}, tag: {tag}, mode: {mode}, router: {str(mode!="0").lower()}, press: {str(mode=="2").lower()}'
        cases.append(f'''
pub fn test_web_publication_module_{mode}() -> bool:
	var d: FixedArray[u8, {n}]=fixed_new()
	if web_bundle_module({args}, edit dst: d.as_mut_slice().take_mut({n-1}))!= -1: return false
	let size=web_bundle_module({args}, edit dst: d.as_mut_slice())
	return size=={n} and d.as_slice().eq_at(0,{want})
''')
    stage['modules']=len(cases)
    return ''.join(cases)
