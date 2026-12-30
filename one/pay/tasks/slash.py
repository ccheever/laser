"""Probe offsets and slash-heavy public round trips with an independent oracle."""
import ctypes as c, json, subprocess, sys
from pathlib import Path

def test(path):
    from artifacts import verified
    files = verified()
    old = json.loads(files['outcomes1.json'])
    new = json.loads(files['outcomes2.json'])
    for family in ('parse_cases','incumbent_cases'):
        assert old[family] == new[family]
    print('All',len(new['parse_cases'])+len(new['incumbent_cases']),'phase 1 JSON expectations unchanged')
    print(sum(a!=b for a,b in zip(old['scanner_cases'],new['scanner_cases'])),'scanner expectations changed')

    lib = c.CDLL(str(Path(path).resolve()))
    p, n, u = c.c_void_p, c.c_size_t, c.c_uint32
    for name, args, result in [
        ('json_parse',[p,p,n],u),
        ('json_parse_range',[p,p,n,u,u],u),
        ('json_root',[p],u),
        ('json_write',[p,u,p],u),
        ('json_copy',[p,p,n],u),
        ('json_end',[p],None),
        ('json_end_out',[p],None),
        ('probe',[p,n,u],u),
    ]:
        fn = getattr(lib,name)
        fn.argtypes, fn.restype = args, result
    doc, out = [c.create_string_buffer(256) for _ in range(2)]
    calls = scans = 0
    try:
        for pad in range(66):
            for tail in [b'/',b'//',b'/'*53,b'/y',b'/\\"',b'\\/\\//',b'/\\u002f',b'/\\uD834\\uDD1E',b'/\\\\',b'/\\n',b'/\xf0\x9d\x84\x9e']:
                text = b'"' + b'x'*pad + tail + b'"'
                for raw in [text, b'{'+text+b':['+text+b']}']:
                    want = json.dumps(json.loads(raw),ensure_ascii=False,separators=(',',':')).encode()
                    for ranged in [True, False]:
                        buf = c.create_string_buffer(b'\xff'+raw+b'\0' if ranged else raw)
                        source = buf.raw
                        status = lib.json_parse_range(doc,buf,len(raw)+2,1,len(raw)+1) if ranged else lib.json_parse(doc,buf,len(raw))
                        assert status == 0 and buf.raw == source, (raw,ranged)
                        length = lib.json_write(doc,lib.json_root(doc),out)
                        dest = c.create_string_buffer(length)
                        assert lib.json_copy(out,dest,length)==length and dest.raw==want,(raw,want,dest.raw)
                        calls += 1
            for delimiter in [b'',b'/',b'"',b'\\',b'\x1f',b'\0',b'z']:
                raw=b'a'*pad+b'/'+delimiter+b'b'*32
                for start in range(len(raw)+1):
                    expected=next((i for i in range(start,len(raw)) if raw[i]<32 or raw[i] in (34,47,92)),len(raw))
                    assert lib.probe(raw,len(raw),start)==expected,(raw,start)
                    scans += 1
        invalid=[b'"/',b'"/\n"',b'"/\x00"',b'"/\xff"',b'"/\\uD800"',b'"/\\uDC00"',b'"/" /',b'['*513+b'"/"'+b']'*513]
        for raw in invalid:
            assert lib.json_parse(doc,raw,len(raw))!=0 and lib.json_root(doc)==0xffffffff
    finally:
        lib.json_end(doc)
        lib.json_end_out(out)
    print(calls,'slash-heavy successful parses and exact serializations,',scans,'probe results and',len(invalid),'rejections passed')

if __name__=='__main__':
    if len(sys.argv)==2:
        subprocess.run([sys.executable,'-B',__file__,sys.argv[1],'--worker'],check=True,timeout=30)
    else:
        test(sys.argv[1])
