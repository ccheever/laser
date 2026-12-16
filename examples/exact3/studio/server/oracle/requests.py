from pathlib import Path
import re,random,subprocess

def corpus():
    rows=[]
    def add(s,port=80):
        rows.append(str(port)+' '+(s.encode() if isinstance(s,str) else s).hex())
    for s in ['','G','\n','\r\r\n','GET\r\n',' GET /\n','GET  HTTP/1.1\n','GET /\n','GET / HTTP/2\n',
              'GET / HTTP/1.2\n','GET / HTTP/1.1 \n','G\t / HTTP/1.0\n','G\x7f / HTTP/1.0\n',
              'GET / HTTP/1.1\r\n\r\n',b'\xff\n',b'a'*8193]:
        add(s)
    for host in ['localhost','LOCALhost:80','127.0.0.1','[::1]','[::1]:80','[::1]x80','[::2]',
                 '[::1]:080','127.0.0.1:81','localhost:','', 'localhost:080']:
        add(f'GET /board?x HTTP/1.0\nHost: {host}\n\n')
    for h in ['','Host: localhost','Authorization: a\nAuthorization: a','Origin: x\nOrigin: y',
              'Sec-Fetch-Site: none\nSec-Fetch-Site: none','Transfer-Encoding: x','Bad',':','x y:',
              'X:\rX','X:\x00','X:\x7f','X:\t \t','Origin: http://LOCALHOST:80','Origin: null',
              'Sec-Fetch-Site: none','Sec-Fetch-Site: same-site','Sec-Fetch-Site: cross-site',
              'Content-Length: 0\nContent-Length: 0',"!#$%&'*+-.^_\x60|~azAZ09: x",'X:\x1f','X: ~',
              'X: \u00a0', 'X: é','X:'+'a'*8189,'X:'+'a'*8190,'X:\n'*62+'X:', 'X:\n'*63+'X:']:
        add(f'GET / HTTP/1.1\nHost: localhost\n{h}\n\n')
    for size in (16383,16384,16385):
        a='GET / HTTP/1.1\nHost: localhost\nX:'+'a'*8170+'\nY:'
        add(a+'b'*(size-len(a)-2)+'\n\n')
    for n in ['','0','1','+4','-1','010','4\u00a0','4194303','4194304','4194305','999999999999999',
              '18446744073709551615','18446744073709551616','999999999999999999999999999','99999999999999999999999999x']:
        add(f'POST /read HTTP/1.1\r\nHost: localhost\r\nAuthorization: Bearer fixture\r\nContent-Length: {n}\r\n\r\ns')
    for target in ['?x','é','select','/read','/select/name','/','/board/a']:
        add(f'POST {target} HTTP/1.1\r\nHost: 127.0.0.1:4740\r\nOrigin: http://127.0.0.1:4740\r\nSec-Fetch-Site: same-origin\r\nAuthorization: bEARER fixture\r\n\r\n',4740)
    for h in ['','Origin: https://localhost','Sec-Fetch-Site: none','Authorization: Basic fixture',
              'Authorization: Bearer fixturE','Authorization: Bearer fixture','Authorization: Bearer ',
              'Authorization: Bearer deadbeef','Origin: http://localhost:9999','Origin: null']:
        add(f'POST /read HTTP/1.1\nHost: localhost\n{h}\n\n')
    for suffix in ['','\r\n','\r\n\r\n']:
        add('POST /read HTTP/1.1\r\nHost: localhost\r\nAuthorization: Bearer fixture'+suffix)
    rng=random.Random(2147)
    for _ in range(48):
        x=bytearray(b'GET /index.html HTTP/1.1\r\nHost: localhost\r\n\r\n')
        x[rng.randrange(len(x))]=rng.randrange(256)
        add(x)
    return '\n'.join(rows)+'\n'

def reader(rust,function):
    def method(name):
        return re.search(r'(?ms)^    fn '+name+r'\(.*?^    }',rust)[0]+'\n'
    return (Path('oracle/reader.rs').read_text()
        +rust[rust.index('const MAX_HEADER_LINE'):rust.index('const MAX_STATIC_FILE_BYTES')]
        +function('is_safe_segment')+function('decode')
        +re.search(r'(?m)^type Answer.*',rust)[0]+'\nimpl Server {\n'
        +''.join(method(m) for m in ('allowed_host','allowed_origin','read','authorize_bearer'))
        +'}\n'+rust[rust.index('fn trim_http_ows'):rust.index('fn write_all_with_deadline')]+rust[rust.index('fn read_bounded_line'):rust.index('fn reason(')])

def literal(h):
    return 'b"'+''.join(chr(b) if 32<=b<127 and b not in (34,92) else '\\x%02x'%b for b in bytes.fromhex(h))+'"'

def replay(data):
    body=Path('oracle/replay.lsrk').read_text()
    for i,line in enumerate(data.splitlines()):
        port,raw,code,m,p,b=line.split('\t')
        body+=f'\npub fn test_request_{i}() -> bool:\n\tfacets no_gc, fuel\n'
        body+=f'\treturn ss_case(s:{literal(raw)},port:{port},code:{code},m:{literal(m)},p:{literal(p)},b:{literal(b)})\n'
    return body
