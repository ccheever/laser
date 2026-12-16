"""Format the pin's message literals and plural branches in Rust."""
import json,re,random,shutil
import group_runner as g
from wire import literal

def messages():
    paths=g.rust/'contract/cli/src'
    data=(paths/'forma.rs').read_text()
    usage=data.split('const USAGE: &str = "',1)[1].split('";',1)[0]
    yield 0,usage+'\n'
    for name,start,skip in [('forma',1,(0,7,8,9)),('forma_serve',32,(3,12,37,38,39))]:
        src=(paths/(name+'.rs')).read_text()
        r=re.findall(r'(?:format|e?println)!\(\s*("(?:[^"\\]|\\.)*")',src)
        for i,raw in enumerate(dict.fromkeys(r)):
            if i in skip:continue
            yield start+i,json.loads(raw)
    src=(paths/'forma_serve.rs').read_text()
    others=re.findall(r'error\("([^"]+)"\)|"message": "([^"]+)"',src)
    for i,message in enumerate(dict.fromkeys(a or b for a,b in others)):
        yield 100+i,message

def generate(seen):
    w=g.work
    src=(g.rust/'contract/cli/src/forma.rs').read_text()
    summary=src[src.index('            let tokens =\n'):src.index('            ExitCode::SUCCESS\n        }\n        ("eval"')]
    summary=summary.replace('folding.tokens.len()', 'total').replace('params.iter().filter(|p| p.param.kind != "icon").count()', '(count-icons)')
    summary=summary.replace('params.len()', 'count').replace('design.axes.len()', 'axes').replace('folding.tuples', 'tuples').replace('path.display()', 'path').replace('println!(', 'print!(')
    arms=[]
    for i,fmt in messages():
        if i==0:fmt=fmt.replace('{','{{').replace('}','}}')
        else:fmt=re.sub(r'\{[^}]*\}','{}',fmt)
        assert i==0 or fmt.count('{}')<=2
        args='' if i==0 else ', a, b' if fmt.count('{}')==2 else ', a' if '{}' in fmt else ''
        arms.append(f'{i}=>format!(r###"{fmt}"###{args}),')
    code=(g.oracle/'messages.rs').read_text().replace('ARMS','\n'.join(arms)).replace('SUMMARY',summary)
    (w/'messages.rs').write_text(code)
    g.run(2,'compile_messages',['rustc','--edition=2024','messages.rs','-o','messages-ref'])
    entries=[]
    for i,_ in messages():
        for a,b in [("",""),("app.forma","a reason"),("ab界","7")]:entries.append((0,i,a,b,0,0,0,0))
    for n in range(8):
        for count in range(3):entries.append((1,n+count,'app.forma','',count,count//2,n%3,n))
    for pid in (0,1,77,2**32-1):
        for hi,lo in [(0,0),(0,15),(0,2**64-1),(1,0),(2**64-1,2**64-1)]:
            entries.append((2,pid,'','',hi,lo,0,0))
    for n in (0,1,13,2**32,2**64-1):entries.append((3,n,'6-a1','',0,0,0,0))
    (w/'messages.tsv').write_text(''.join('\t'.join(map(str,row))+'\n' for row in entries))
    lines=g.run(2,'reference_messages',['./messages-ref']).splitlines()
    out=[(g.oracle/'messages.in').read_text()]
    for i,(r,line) in enumerate(zip(entries,lines,strict=True)):
        kind,key,a,b,p,q,x,y=r
        args=f'kind: {kind},key: {key},a: {literal(a.encode())},b: {literal(b.encode())},p: {p},q: {q},x: {x},y: {y},expected: {literal(bytes.fromhex(line))}'
        out.append(f'\npub fn test_cli_messages_{i}() -> bool:\n\tfacets no_gc, fuel\n')
        out.append(f'\treturn cli_message_check({args})\n')
    (w/'messages_test.lsrk').write_text(''.join(out))
