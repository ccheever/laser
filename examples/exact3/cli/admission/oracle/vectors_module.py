"""Build input and expected output loans from the stock file tree and outcome."""
import json
from replay import lit
from vectors_fmt import words,string

def compact(value):
    return json.dumps(value,ensure_ascii=False,separators=(',',':'))

def refusal(d):
    f,=d['fixes']
    return words(0)+b''.join(map(string,[d['message'],d['lost'],d['expected'],f['title'],*f['action']['argv']]))

def projection(release):
    surface=release['surface']
    entries=surface['entries']
    raw=string(surface['artifact_id'])+words(len(entries))
    for row in entries:
        raw+=b''.join(string(row[k]) for k in ('package_id','symbol_kind','symbol_name'))
        commands=row.get('view_commands',[])
        raw+=words(len(commands))+b''.join(map(string,commands))
    routes=release.get('protocol_routes',{})
    raw+=words(len(routes))
    for name,route in routes.items():raw+=string(name)+string(route)
    raw+=words(len(release['grants']))
    for grant in release['grants']:raw+=string(compact(grant))
    return list(raw)

def cases(oracle):
    answers=list(map(json.loads,(oracle/'modules.jsonl').read_text().splitlines()))
    for (target,name,file,manifest,setup),(out,text,findings,_,_),tree in answers:
        d=findings[0] if findings else None
        message=d['message'] if d else ''
        inspect=target=='inspect'
        if inspect and name in ['ios','macos','android','web']:
            mode=['ios','macos','android','web'].index(name)+2
            arg=words(mode)+string('.')
        elif target=='new' and file is None and not message.startswith('invalid local module'):
            mode=1
            arg=words(1)+string('local/'+name)+string(name)+string('.')
        else:
            mode=0
            arg=refusal(d)
        yield ['arg',target,name,file is not None,list(arg)]
        if mode==0:continue
        if d:
            kind,subject,detail=0,'',message
            if message.startswith('app.json: '):kind,detail=1,message[10:]
            if setup=='exists':kind,subject,detail=2,name,message.split(': ',1)[1]
            if setup=='receipt':kind,subject,detail=3,file,message.split(': ',1)[1]
            yield ['failure',inspect,kind,subject,detail,list(refusal(d))]
        if mode==1:
            if not setup and manifest is not None:
                if not d: expected=words(1)+tree['app.json'][1].encode()
                elif message.startswith('app.json: '):expected=b''
                else:expected=words(2)+message.encode()
                yield ['manifest',manifest,'local/'+name,list(expected)]
            if not d:
                packet=words(len(out['files']))
                for path in out['files']:
                    packet+=string(path.split('/',2)[2])+string(tree[path][1])
                created=words(1)+string(compact(out))+string(text)
                yield ['files',name,list(packet),list(created)]
        elif not d:
            saved=tree[file][1] if file else ''
            release=json.loads(saved) if saved else out['surface']
            assert release==out['surface']
            value=dict(files=out['files'],link=out['link'],surface=release,target=out['target'])
            expected=words(2 if file else 1)+string(compact(value))+string(text)+saved.encode()
            yield ['inspect',tree['app.json'][1],compact(release),projection(release),name,file or '',bool(file),True,list(expected)]
        elif message in ('Missing receipt directory','web providers are pinned in the publication'):
            yield ['inspect',tree['app.json'][1],'{}',[],name,file,True,file!='/',list(refusal(d))]
    for row in traces():yield ['steps',*row]
    for row in receipts():yield ['receipt',*row]

def traces():
    # Explicitly enumerate effect order. Each tuple is request, reply, count.
    failed={2:"Expected a regular app.json file.",3:"Expected a modules directory inside the app.",
            4:"failed to write whole buffer",5:"app.json changed during module creation"}
    def emit(rows,ordinal=0,op=0,reason=0,prefix=0):
        items=[]
        for v in [*rows,0]:items.extend((v,0,0) if isinstance(v,int) else v)
        return [items,reason==5,op,reason,prefix,ordinal,failed.get(reason,'')]
    begin=[1,2,3,4,5]
    root=begin+[(6,2,0),7,8,9,10]
    written=[(11,3,0),(11,0,1),(11,0,3),12]
    one=lambda i:[13,14,(15,0,i+5),16]
    files=sum([one(i) for i in range(5)],[])
    ready=root+written+files
    yield emit(ready+[17,18,21],4)
    yield emit(begin+[6,8,9,10,(11,0,4),12]+files+[17,18,21],4)
    yield emit(ready+[17,(19,1,0),20,21],4,17,5)
    yield emit([(1,2,0)],0,1,2)
    yield emit([*root[:7],(8,2,0),21],0,8,3)
    yield emit(begin[:4]+[(5,4,0),21],0,5,1,1)
    yield emit(root+[11,20,21],0,11,4)
    yield emit(root+written+[13,14,15,16,19,20,21],0,15,4)
    yield emit(root+written+[13,14,(15,3,0),(15,0,2),(15,0,3),16]+files[4:]+[17,18,21],4)
    for op in range(1,11):
        tail=[] if op<=2 else ([21] if op<=9 else [20,21])
        yield emit(root[:op-1]+[(op,1,0)]+tail,0,op,3 if op==8 else 1,int(op==1))
    yield emit(root+[(11,1,0),20,21],0,11,1)
    yield emit(root+written[:-1]+[(12,1,0),20,21],0,12,1,2)
    for i in [0,4]:
        for op in [13,14,15]:
            tail=([16] if op==15 else [])+[(19,1,0),20,21]
            yield emit(root+written+files[:4*i+op-13]+[(op,1,0)]+tail,i,op,1)
    for op in (17,18):
        yield emit(ready+([17] if op==18 else [])+[(op,1,0),19,20,21],4,op,1)

def receipts():
    for rows,committed,error in [
        ([(1,0,0),(2,0,7),(3,0,0)],7,0),
        ([(1,0,0),(2,2,0),(2,0,1),(2,0,6),(3,0,0)],7,0),
        ([(1,1,0)],0,1),
        ([(1,0,0),(2,0,2),(2,1,0),(4,1,0)],2,2),
        ([(1,0,0),(2,0,7),(3,1,0),(4,0,0)],7,3),
        ([(1,0,0),(2,0,0),(4,0,0)],0,4)]:
        yield [list(sum(rows,()))+[0,0,0],committed,error]

def replay(oracle):
    args={'arg':'target name receipt expected','manifest':'s package expected','files':'name expected created',
        'failure':'inspect kind subject detail expected','inspect':'manifest release row host output receipt parent expected',
        'steps':'steps changed failure reason prefix file expected','receipt':'steps written error'}
    def k(v):
        if isinstance(v,list):return lit(bytes(v))
        if isinstance(v,str):return lit(v)
        return str(v).lower()
    parts=[(oracle/'module_vectors.lsrk').read_text()]
    indices={}
    for kind,*v in cases(oracle):
        names=args[kind].split()
        assert len(v)==len(names)
        i=indices.get(kind,0)
        indices[kind]=i+1
        params=', '.join(name+': '+k(value) for name,value in zip(names,v))
        parts.append(f"""pub fn test_xcli_module_{kind}_{i}() -> bool:
	facets fuel
	return xcli_m_{kind}_test({params})""")
    return '\n'.join(parts)+'\n'

def wasm(oracle,w):
    (w/'module.json').write_text(json.dumps(list(cases(oracle))))
