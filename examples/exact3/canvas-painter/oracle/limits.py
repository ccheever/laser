"""Compare private point allowance and commit boundaries in isolated copies."""
import os, gzip, hashlib, shutil, re
from pathlib import Path

def probe(s,r,run,e):
    logs=[]
    for name in ['reference','integrated']:
        root=s/name
        os.environ["CARGO_TARGET_DIR"]=str(s/("trace-target-"+name))
        if not root.exists():
            shutil.copytree(r,root,ignore=shutil.ignore_patterns('.git','target'))
        src=root/'canvas-painter/src/translate.rs'
        text=((r/'canvas-painter/src/translate.rs') if name=='reference' else src).read_text()
        if name=='reference':
            key='Ok(()) => Ok(pass.list),'
            value='Ok(()) => {println!("CP left {} {}",pass.left.0,pass.blur_left);Ok(pass.list)},'
        else:
            key='Ok(commands::publish(&mut self.h, &self.images))'
            value='println!("CP left {} {}",self.h[11],self.h[12]);'+key
        assert text.count(key)==1
        try:
            src.write_text(text.replace(key,value)+'\n'+Path('oracle/limits.rs').read_text())
            out=run('cargo','test','--offline','--locked','-p','exact-canvas-painter','--lib','--','--nocapture','limits::boundary',cwd=root)
            assert any(int(n)>0 for n in re.findall(r'test result: ok\. (\d+) passed',out))
            lines=[line[line.index('CP '):] for line in out.splitlines() if 'CP ' in line]
            logs.append(lines)
            (s/(name+'.limits')).write_text('\n'.join(lines))
        finally:
            src.write_text(text)
    a,b=logs
    assert a==b, next((i,x,y) for i,(x,y) in enumerate(zip(a,b)) if x!=y)
    content='\n'.join(a).encode()
    e['boundaries']=dict(calls=sum('[' in line and not line.startswith('CP [') for line in a),
        constructors=sum(line.startswith("CP [") for line in a),successes=sum(line.startswith('CP left ') for line in a),
        sha256=hashlib.sha256(content).hexdigest())
    print(e['boundaries'])
    (s/'limits.gz').write_bytes(gzip.compress(content,mtime=0))

def replay():
    import re
    from replay import bytes_k
    lines=gzip.decompress(Path('oracle/limits.gz').read_bytes()).decode().splitlines()
    def test(name,body):
        return '\npub fn test_cp_'+name+'() -> bool:\n\tfacets no_gc, fuel\n'+body+'\n'
    def arguments(row):
        return bytes.fromhex(row.split('[')[1].split(']')[0].replace(',',''))
    def expected(row,left):
        payload=row.split('] ',1)[1]
        retained,dash=map(int,payload.split()[-2:])
        count=code=0
        if payload.startswith('ok '):
            count=int(payload.split()[1])
        else:
            reason=payload.split('"')[1].split(': ')[-1]
            code=codes[reason]
        return bytes([code,left,count,4194304-retained if retained else 0,dash])

    codes={v:int(k) for k,v in (row.split("\t") for row in Path("oracle/reasons.tsv").read_text().splitlines())}
    codes.update({'version 2, this host reads 1':5,'unknown opcode 254 at byte 8':7})
    init='\tvar h: FixedArray[u64,512]=fixed_new()\n'
    body=init
    for row in lines[:4]:
        w,y=re.findall(r'\d+',row)[:2]
        err=int('Err' in row)
        body+=f'\tif cp_new(edit h: h.as_mut_slice(),w: {w},y: {y},unit_present: false)!={err}: return false\n'
    tests=[test('dimensions',body+'\treturn h[1]==4294967295 and h[2]==1')]
    for i,row in enumerate(lines[4:23]):
        tests.append(test('invalid'+str(i),init+f'''	var packet: FixedArray[u64,3]=fixed_new()
	if cp_new(edit h: h.as_mut_slice(),w: 16,y: 16,unit_present: true)!=0: return false
	return cp_limit(edit h: h.as_mut_slice(),s: {bytes_k(arguments(row))},expected: {bytes_k(expected(row,0))},counting: false,edit packet: packet.as_mut_slice())'''))
    data=bytearray()
    i=0
    left=0
    for row in lines[23:]:
        if row.startswith('CP left '):
            left=int(row.split()[2])
            assert row.endswith(' 2097152')
        elif row.startswith('CP cuts '):
            data.append(int(row.split()[-1]))
            if len(data)==49*11:
                tests.append(test('sweep'+str(i),f'\treturn cp_sweep(s: {bytes_k(src)},retry: {bytes_k(retry)},expected: {bytes_k(data)})'))
                i+=1
                data.clear()
        else:
            if not data: src=arguments(row)
            if len(data)==5: retry=arguments(row)
            assert arguments(row)==(src if len(data)%11==0 else retry)
            data.extend(expected(row,left))
            left=0
    assert not data and i==13
    return tests
