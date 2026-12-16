from pathlib import Path
import sys,os
root=Path(__file__).resolve().parents[2]
here=Path(__file__).resolve().parent
sys.path.insert(0,str(root/'oracle'))

def tests():
    vectors=[bytes.fromhex(line.split()[1]) for line in (here/'vectors.txt').read_text().splitlines()]
    text=(here/'replay.lsrk').read_text()
    text+='\n'+(here/'links.lsrk').read_text()
    text+='\n'+(here/'layers.lsrk').read_text()
    text+='\n'+(here/'sides.lsrk').read_text()
    marker='if not ks_fx_check_paint'
    text=text.replace(marker, 'if not ks_fx_check_layers(kind: m-10,s:,r: body.tail(a+b).take(c),w:): return false\n\t\t\t'+marker)
    for i in range(0,len(vectors),24):
        raw=b''.join(vectors[i:i+24])
        word=''.join('\\x%02x'%c for c in raw)
        text+=f'\n@export_abi\nfn test_ks_effects_{i}() -> bool:\n\tfacets fuel\n\treturn ks_replay_effects(b"{word}")\n'
    return text

def code():
    from focus import focus
    import re
    # The published callbacks themselves call effects. Use the lead's
    # declaration order, then retain only the reachable declarations.
    saved=sys.argv
    try:
        sys.argv=[saved[0],'build']
        import check
    finally:
        sys.argv=saved
    body=check.production(check.prepare(check.work,{},False))
    main=check.source(['effects/'+p[:-5] for p in (here.parent/'SOURCES.txt').read_text().splitlines()])
    assert body.count(main)==1
    return focus(body,main,tests())

if __name__=='__main__' and sys.argv[1:]==['--joined']:
    sys.argv.pop()
    import check as c, writers, json
    c.work.mkdir(parents=True,exist_ok=True)
    from faults import mutation_pass
    result=mutation_pass(c,sys.modules[__name__],code(),tests())
    result['commands']=c.stage['commands']
    (here.parent/'joined.json').write_text(json.dumps(result,indent=2)+'\n')
    print(result['tests'],len(result['refused']))
elif __name__=='__main__':
    path=Path(os.environ['KMUTATE_ROOT'])/'effects_replay.lsrk'
    path.write_text(code()+'\n'+tests())
    os.execv(os.environ['LASER'],[os.environ['LASER'],'test',str(path),'--json'])
