import json,re,random,struct
from pathlib import Path

def inputs(tree,extra=False):
    f=tree/'cli/tests/fixtures/feedback_redaction.json'
    fixtures=json.loads(f.read_text())
    cases=[r['input'] if 'input' in r else ''.join(r['inputParts'])
           for r in fixtures['redactionCases']+fixtures['reproUrlCases']]
    rust=(tree/'cli/src/ops/feedback/redact.rs').read_text()
    def names(section):
        return re.findall('"([^"]+)"',rust.split('const '+section+':')[1].split('];')[0])
    cases+=['','one','∆🙂','\0a\0b','http://a.b','https://','https://abc','https://a.b/','https://no.dot@host',
            'https://a.b/c///?q','https://a.b#x','https://a.b?x y','https://a.b/\u2004x',
            ' \t\u0085https://a@b@c.d/x#z\u3000','https://a.b/😃','https://@','https://./',
            'https://?none','https://#x','https:///path.name','ftp://u:p@h/?x',
            '://a@b@c://d@e','://[redacted]@h', '://@host','://a\u00a0@b',
            '-----BEGIN ','-----BEGIN PUBLIC-----hey','-----BEGIN PRIVATE KEY-----x',
            '-----BEGIN a\r-----BEGIN ec private-----z-----END xx-----q-----END RSA PRIVATE-----z',
            '-----BEGIN private key-----x-----END xx\n-----END ec private-----y',
            '-----BEGIN RSA PRIVATE-----x-----END PRIVATE KEY-----y-----END RSA PRIVATE-----a',
            'Authorization: Bearer [redacted]','authorization = Basic one',
            'Authorization: token x,','authorization: Digest example','authorization:\vBearer x',
            'PROXY-AUTHORIZATION" \r: "bearer hi all"','Authorization: "Basic a\rb"',
            'Authorization: Bearer ','authorization: TOKEN\tabc','Authorization: Basic x)',
            '--token','--tokenx a','--token =hello','--token=x','--token "x\ry"','--token [redacted]',
            'password: abc','password: abcd','password = abc,','password: "[redacted]"','password: [redacted]',
            'password\n: abcd','pwd =\nword','pwd=abc]','keytoken=abcde','P-TOken=👌',
            'AKIA'+'X'*16,'ASIA'+'0'*16,'ASIA'+'a'*16,'AKIA'+'1'*15,'AKIA'+'1'*17,
            'eyJ1234567.1234567890.12345678','eyJ1234567.1234567890.12345678.']
    for prefix in names('FLAGS'): cases.append(prefix.upper()+' dummy;')
    for key in names('SUFFIXES'): cases.append('test_'+key+' = "dummy text"')
    for p,n in re.findall(r'\("([^"]+)", (\d+)\)',rust):
        cases.append(p.ljust(int(n)-1,'_')+' '+p.ljust(int(n),'_'))
    h='aB1cD2eF3gH4iJ5kL6mN7oP8qR9sT0uV'
    cases.extend([h,h[:-1],h+' '+h,h+'/',h+'+', 'SB6-'+h,'aB0'*12,'aB1cD2eF3gH4iJ5'.ljust(32,'a'),
                  'aB1cD2eF3gH4iJ5k'.ljust(32,'a'),'abcdefghijklmnoABCDE123456789012',
                  'aB1cD2e'.ljust(15,'a')+'abcdefghijklmnopq','aB1cD2'.ljust(15,'2')+'23456789012345678'])
    for key in ['TRUE','false','NULL','None','redacted','Required','optional','string']: cases.append('token='+key)
    cases+=['eyJ1234567.1234567890.1234567','aB0cD1eF2aB3cD4eF56789abcdefABCDEF']
    if extra:
        rng=random.Random(792)
        source=cases+['@','/','\n',' ',':','"',"'",'\r','-----','user','?','#',']',';','=', 'token','token=','a.b', 'a@','://']
        for _ in range(20000):
            cases.append(''.join(rng.choices(source,k=rng.randrange(1,9))))
    return b''.join(struct.pack('<I',len(t))+t for t in map(str.encode,cases))

def rows(data):
    def get():
        nonlocal data
        n,=struct.unpack_from('<I',data)
        s=data[4:4+n]
        data=data[4+n:]
        return s
    while data:
        s,a,u=get(),get(),get()
        matches,hits=struct.unpack_from('<II',data)
        data=data[8:]
        yield s,a,u,matches,hits
