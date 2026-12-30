"""Compare exact results, including parser errors, across all offsets of small adversarial inputs."""
import ctypes as c, itertools, subprocess, sys
from pathlib import Path

def test(path):
    library = c.CDLL(str(Path(path).resolve()))
    pointer, length, word = c.c_void_p, c.c_size_t, c.c_uint32
    for name, args, result in [
        ('json_parse',[pointer,pointer,length],word),
        ('json_parse_range',[pointer,pointer,length,word,word],word),
        ('json_root',[pointer],word),
        ('json_end',[pointer],None),
    ]:
        fn = getattr(library,name)
        fn.argtypes, fn.restype = args, result
    actual, baseline = [c.create_string_buffer(256) for _ in range(2)]
    seed = b'{"existing":[1,2,3]}'
    n = 0
    try:
        for raw in [b'', b'\xff[0,-1.2e2,null,true]a', b'\xfe"\xe2\x82\xac"\x80', b'{}[false]', b'\x00"0123456789ABCDEF0123456789ABCDE\\t"\x7f']:
            buf = c.create_string_buffer(raw)
            bounds = [*range(len(raw)+2),0xffffffff]
            for start, limit in itertools.product(bounds, repeat=2):
                assert library.json_parse(actual, seed, len(seed)) == 0
                have = library.json_parse_range(actual, buf, len(raw), start, limit)
                if start <= limit <= len(raw):
                    sub = raw[start:limit]
                    want = library.json_parse(baseline, sub, len(sub))
                    want_root = library.json_root(baseline)
                else:
                    want, want_root = 0xffff0001, 0xffffffff
                assert (have,library.json_root(actual)) == (want,want_root), (raw,start,limit)
                assert buf.raw[:-1] == raw
                n += 1
    finally:
        for doc in actual, baseline:
            library.json_end(doc)
    print(n, 'range status, root and input comparisons passed')
if __name__ == '__main__':
    if len(sys.argv) == 2:
        subprocess.run([sys.executable,'-B',__file__,sys.argv[1],'--worker'],check=True,timeout=30)
    else:
        test(sys.argv[1])
