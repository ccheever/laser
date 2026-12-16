from group import *
from linked import imports
from source import *

def suite(data):
    src=[(folder/'replay.lsrk').read_text(),(folder/'page_tests.lsrk').read_text()]
    from itertools import accumulate
    labels=[r[2] for r in data if r[0]=='name']
    defaults=[r for r in data if r[0]=='field'][:72]
    assert [r[1] for r in defaults]==list(range(72))
    def ends(values):
        return words(list(accumulate(len(v.encode()) for v in values)))
    names=raw(''.join(labels))
    src.append(f'pub fn test_lc_labels() -> bool:\n\tfacets fuel\n\treturn lcm_check_names(tape: {names}, offsets: {ends(labels)})\n')
    order=[i for i in range(58) if i!=4]+[4]+list(range(58,72))
    fields=[]
    for i in order:
        field=defaults[i][2]
        fields.append(len(field))
        fields.extend(field)
    values=[r[-1] for r in defaults]
    tape=words([x if x<2**31 else x-2**32 for x in fields])
    default=raw(''.join(values))
    src.append(f'pub fn test_lc_default() -> bool:\n\tfacets fuel\n\treturn lcm_check_default(tape: {tape}, expected: {default}, offsets: {ends(values)})\n')
    for i,(tag,*args) in enumerate(data):
        if tag in ['control','declared']:
            threshold,index,excess,cross,expected=args if tag=='control' else [False,0,0,False,args[0]]
            call=f'lcm_check_control(declared: {str(tag=="declared").lower()}, threshold: {str(threshold).lower()}, index: {index}, excess: {excess}, cross: {str(cross).lower()}, expected: {words(expected)})'
        elif tag=='direction':
            mode,tape,rules,(wrong,reversed)=args
            call=f'lcm_check_direction(mode: {mode}, data: {words(tape)}, rules: {words(rules)}, wrong: {wrong}, reversed: {reversed})'
        elif tag=='percent':
            p,binary,f,debug,read_value,browser,errors=args
            packed=words([x if x<2**31 else x-2**32 for x in f])
            call=f'lcm_check_percent(p: {p}, binary: {str(binary).lower()}, packed: {packed}, debug: {raw(debug)}, read: {raw(read_value)}, browser: {raw(browser)}, expected: {raw("".join(errors))}, count: {len(errors)}, first: {len(errors[0]) if errors else 0})'
        elif tag=='field':
            row,f,debug,expected=args
            packed=words([x if x<2**31 else x-2**32 for x in f])
            call=f'lcm_check_field(row: {row}, packed: {packed}, debug: {raw(debug)}, expected: {raw(expected)})'
        elif tag=='decimal':
            (lo,hi,exp),answer=args
            call=f'lcm_decimal_test(lo: {lo}, hi: {hi}, exp: {exp}, ok: {str(answer is not None).lower()}, expected: {raw(answer or "")})'
        elif tag=='agree':
            a,b,ok=args
            call=f'lc_computed_agree(a: {raw(a)}, b: {raw(b)})=={str(ok).lower()}'
        elif tag=='threshold':
            cross,excess,w,h=args
            call=f'lc_observe_threshold(excess: {excess}, cross: {str(cross).lower()})=={w+h*65536}'
        else:
            a=b=label=''
            index=row=code=0
            flag=True
            if tag=='name': kind=0; row,expected=args
            elif tag=='expand':
                kind=1
                a,ok,expected=args
                if not ok: code={'balanced repeat()':-2,'repeat(count, tracks)':-3}[expected]
            elif tag=='browser':
                kind=2
                row,a,b,expected=args
                flag=a is not None
            elif tag=='measure':
                kind=3
                row,flag,expected=args
                row%=2**32
            else:
                assert tag=='difference'
                kind=4
                label,index,row,a,b,expected=args
            call=f'lcm_check(kind: {kind}, row: {row}, index: {index}, defined: {str(flag).lower()}, a: {raw(a or "")}, b: {raw(b or "")}, label: {raw(label)}, expected: {raw(expected)}, code: {code})'
        src.append(f'pub fn test_lc_computed_{i}() -> bool:\n\tfacets fuel\n\treturn {call}\n')
    return '\n'.join(src)

def challenge():
    from faults import mutations
    data=list(map(json.loads,lzma.decompress((folder/'cases.jsonl.xz').read_bytes()).splitlines()))
    return mutations(imports()+production('computed'),suite(data),data)

def vendor():
    base=Path('../../base/snapshot')
    latest=max(p for p in base.iterdir() if p.name.isdigit())
    files={}
    for path in sorted(Path('computed/vendor/base').rglob('*.lsrk')):
        original=latest/path.relative_to('computed/vendor/base')
        assert path.read_bytes()==original.read_bytes(),path
        files[str(path)]=latest.name
    for local,actual in [('keywords','styles/names'),('engine','engine/engine')]:
        copy=Path('computed/vendor/corpus',local+'.lsrk')
        assert copy.read_bytes()==Path(actual+'.lsrk').read_bytes(),copy
        files[str(copy)]=actual
    for name in ('types.lsrk','lib.lsrk'):
        units=Path('computed/vendor/layout/unit',name)
        assert units.read_bytes()==Path('../unit',name).read_bytes()
        files[str(units)]='layout/unit/'+name
    print('base snapshot',latest.name,files,flush=True)
    return files

def main():
    if sys.argv[1:]==['faults']:
        print(challenge()['stats'])
        return
    if sys.argv[1:]==['replay']:
        # Use the same entry validation as full, without group replay's CPU cap.
        data=lzma.decompress((folder/'cases.jsonl.xz').read_bytes())
        tests=suite(list(map(json.loads,data.splitlines())))
        print(test(imports()+production('computed')+'\n'+tests,tests.count('pub fn test_lc_')))
        return
    if sys.argv[1:] not in [[],['full']]:
        raise SystemExit('expected full, replay, faults, probes, integration, harvest or bench')
    from probes import differential
    from integrate import integration
    from collections import Counter
    files=vendor()
    verify('computed',modules,suite,{},differential,imports=imports())
    path=folder.parent/'evidence.json'
    report=json.loads(path.read_text())
    report['commands']=COMMANDS
    report['vendors']=files
    data=lzma.decompress((folder/'cases.jsonl.xz').read_bytes())
    report['vectors']=dict(Counter(json.loads(line)[0] for line in data.splitlines()))
    report['vector_sha256']=hashlib.sha256(data).hexdigest()
    report['mutations']=challenge()
    report['rung3']=integration()
    path.write_text(json.dumps(report,indent=2)+'\n')
    print('Refused',report['mutations']['stats']['failed'],'seeded faults')
    if not report['rung3']['passed']:
        print('Rung 3 unavailable. The adapter matched the failing stock suite.')
if __name__=='__main__': main()
