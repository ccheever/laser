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
