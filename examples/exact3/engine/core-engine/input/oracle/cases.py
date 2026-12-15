import re,json,random

def gesture_inputs(tree):
    table=json.loads((tree/'scene/tables/scene.json').read_text())
    ids={''.join(x.capitalize() for x in k.split('-')):i for k,i in table['native_events']}
    source=(tree/'engine/core-engine/src/gesture_commit.rs').read_text().split('#[cfg(test)]')[1]
    cases=[(ids[k],s) for k,s in re.findall(r'(?:NativeEvent::|\()([A-Z]\w+), "([^"]*)"',source)]
    cases.extend((ids['TransformGeometry'],v) for v in re.findall(r'"([^"]*)"',source.split('for invalid in [')[1].split(']')[0]))
    assert len(cases)==17, cases
    cases.extend((i,'') for i in range(40))
    cases.extend((i,'x') for i in (9,10,14,15,37))
    for tag in [11,12,16,29]:
        for first in ['0','-0','-1','1e40','3.4028234663852886e38','3.40282348e38','NaN','inf','1 ','+3.','4e-330','0'*254,'0'*255]:
            cases.append((tag,first+',1'))
        cases.extend((tag,v) for v in ['1,1e100','1,2,','1,','1','1,NaN','0,-0'])
    for tag,good in [(24,'1,1,1,1'),(13,'1,2,3,4,5,6'),(25,'1,2,3,4,1,1,15'),(26,'1,2,3,4,0,0,0'),(27,'1,2,3,4,0,0,0')]:
        cases.append((tag,good))
        for i in range(len(good.split(','))):
            a=good.split(',')
            a[i]='1e40'
            cases.append((tag,','.join(a)))
    cases.extend((26,'1,2,3,4,'+s) for s in ['-1,0,0','1,2,1','1,1,0.2','1,1,-1','1,0,15','0,0,5','0,1,10'])
    cases.extend((13,'1,2,'+s+',4,5,6') for s in ['-1','1e-46','1e-45','1e100'])
    rng=random.Random(342)
    cases.extend((rng.choice([11,12,16,29]),f'{rng.random()},{rng.randrange(100)}') for _ in range(12))
    return ''.join(f'{i}\t{s}\n' for i,s in dict.fromkeys(cases))

def replay(rows):
    tests=[]
    for j,line in enumerate(rows.splitlines()):
        tag,text,code,words=line.split('\t')
        if j%12==0:
            tests.append(f'@export_abi\npub fn test_ce_input_gesture_{j}() -> bool:\n\tvar a:FixedArray[u64,13]=fixed_new()')
        tests.append('\tfor i in 0..<13:\n\t\ta[i]=99')
        tests.append(f'\tif ce_parse_core_gesture_commit(kind:{tag},appkit:true,value:b"{text}",edit dst:a.as_mut_slice())!={code}: return false')
        for i,v in enumerate(json.loads(words)[:int(code)>>8]):
            tests.append(f'\tif a[{i}]!={v}: return false')
        if int(code)>>8<13:
            tests.append(f'\tfor i in {int(code)>>8}..<13:\n\t\tif a[i]!=99: return false')
        if j%12==11: tests.append('\treturn true')
    if tests[-1]!='\treturn true': tests.append('\treturn true')
    return '\n'.join(tests)+'\n'
