"""Reconstruct loans from stock source graphs and compare complete lines."""
import json
from pathlib import Path
from verify_vectors import literal

def compact(obj):
    return json.dumps(obj,sort_keys=True,ensure_ascii=False,separators=(',',':'))

def generate(g):
    tests=[Path(__file__).with_name('output.in').read_text()]
    folder=g.work/'graph-fixture'
    folder.mkdir(exist_ok=True)
    def stock(*args):
        reply=g.run(2,'graph_'+str(len(tests)),[g.target/'release/contract',*args],
                    cwd=folder,exits=(0,1),EXACT_ROOT=str(g.rust))
        return reply.replace(str(folder.resolve()),'$APP').replace(str(g.rust.resolve()),'$ROOT')

    def graph(expected,bad=False):
        doc=json.loads(expected)
        text=bytearray()
        rows=[]
        def row(tag,path='',name='',version='',root='',manifest=''):
            rows.append(tag)
            for s in (path,name,version,root,manifest):
                b=s.encode()
                rows.extend((len(text),len(b)))
                text.extend(b)
        for path in doc['consulted']:row(0,path)
        for e in doc['errors']:
            row(1,'!' if bad else json.dumps(e,ensure_ascii=False))
        for p in doc['packages']:row(2,**p)
        for src in doc['sources']:
            p=dict(src)
            tag=['app','pinned','builtin','package'].index(p.pop('origin'))+3
            row(tag,name=p.pop('package',''),**p)
        code=f'pub fn test_cli_graph_{len(tests)}() -> bool:\n\tvar rows: FixedArray[u32,{max(1,len(rows))}]=fixed_new()\n'
        for i,v in enumerate(rows):
            if v:code+=f'\trows[{i}]={v}\n'
        assert len(expected.encode())<8192
        tests.append(code+f'\treturn cli_graph_compare(text: {literal(bytes(text))},rows: rows.as_slice().take({len(rows)}),sweep: {str(bad).lower()},expected: {literal(expected.encode())})\n')
    def pretty(expected):
        value=compact(json.loads(expected))
        assert len(expected.encode())<8192
        tests.append(f'pub fn test_cli_pretty_{len(tests)}() -> bool:\n\treturn cli_pretty_compare(data: {literal(value.encode())},expected: {literal(expected.encode())})\n')
    for path,src in [('app.contract','component App\n  view\n    text "ok"\n'),('日.contract','unknown statement\n'),
                     ('import.contract','use "./missing.contract"\n'),('absent.contract',None)]:
        if src:(folder/path).write_text(src)
        graph(stock('sources',path))
        pretty(stock('why',path,'App','--json'))
    pretty(stock('previews','app.contract','--json'))
    package=dict(name='a日',version='0.1.0',root='/dir',manifest='z\n"x"')
    sources=[dict(path='a',origin=kind) for kind in ('app','pinned','builtin')]
    sources.insert(0,dict(path='b',origin='package',package=package['name'],**{k:v for k,v in package.items() if k!='name'}))
    for errors in ([],[None],[{'z':1,'a':[True]},{}]):
        doc=dict(consulted=['a','b'],errors=errors,packages=[package,package],sources=sources)
        graph(compact(doc)+'\n',errors==[None])
        if errors==[None]:
            graph(compact(dict(doc,sources=sources[:1]))+'\n',True)
    graph(compact(dict(consulted=[],errors=[],packages=[],sources=[]))+'\n')
    (g.work/'output_test.lsrk').write_text('\n'.join(tests))
