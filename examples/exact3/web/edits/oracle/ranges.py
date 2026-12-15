import json, random, re

def cases(tree):
    for file in ['paint_edits.rs', 'paint_edits/accepted.rs']:
        src=(tree/'web/tests'/file).read_text()
        for a,b in re.findall(r'\.replace\(("(?:[^"\\]|\\.)*"), ("(?:[^"\\]|\\.)*")\)',src):
            yield json.loads(a), json.loads(b), False
    for a,b in [('', ''),('0',''),('1','1"x"'),('"x"','1"x"'),('','1'),('\n','1\n'),('1','2'),('0.2','0.75'),
                ('1px','2px'),('x','y'),('a\nb','a\nc'),('a\n','a'),
                ('a','a\n'),('a\nb','ab'), ('a\nb','x\nb'),
                ('"é"','"ê"'),(' "a"\r\n',' "hello"\r\n'),
                ('\u2003x=3','\u2003x=4'),('x=0','x=0.5'),
                ('x=1','x=-1'),('x=2','x=3x'),('x=3','x=4 #'),
                ('"abc"','"abc'),('0 2','3 4'),('1\n1','2\n2'),
                ('1','"hi"'),('\x60x\x60','\x60y\x60'),('1.2','1.21'),('x=2','x=23'),
                ('x=3 5','x=32 5'),('1 // 2','1 // 3')]:
        for token in [False, True]:
            yield a,b,token
    rng=random.Random(4073)
    for _ in range(24):
        s=rng.choice(['','A\n','x\n\ny\n'])+'  text "é" opacity='
        a,b=[str(rng.randrange(10000)) for i in range(2)]
        yield s+a+'\n',s+b+'\n',False

def literal(s):
    return 'b"'+''.join(chr(x) if 32<=x<=126 and x not in (34,92) else f'\\x{x:02x}' for x in s.encode())+'"'

def replay(vectors):
    for i,(a,b,t,result) in enumerate(vectors):
        if i%10==0:
            yield f'pub fn test_web_edits_shift_{i}() -> bool:'
        answer=[0]*6
        if result:
            answer=[1 if result['file']=='app.contract' else 2]+[result[k] for k in ('start','end','line','column','delta')]
        inputs=[literal(a),literal(b),str(t).lower(),*map(str,answer)]
        args=', '.join(f'{k}: {v}' for k,v in zip('a b t file start end line column delta'.split(),inputs))
        yield f'  if not web_edits_check_shift({args}): return false'
        if i%10==9 or i+1==len(vectors):
            yield '  return true'
