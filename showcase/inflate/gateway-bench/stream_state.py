"""Inspect stock streaming zlib's boundary state; this is not another decoder."""
import ctypes as C
import hashlib
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
EXT = HERE.parents[2].parent / '_src/a0b'

class Stream(C.Structure):
    _fields_ = [('next_in', C.c_void_p), ('avail_in', C.c_uint), ('total_in', C.c_ulong),
                ('next_out', C.c_void_p), ('avail_out', C.c_uint), ('total_out', C.c_ulong),
                ('msg', C.c_void_p), ('state', C.c_void_p), ('zalloc', C.c_void_p),
                ('zfree', C.c_void_p), ('opaque', C.c_void_p), ('data_type', C.c_int),
                ('adler', C.c_ulong), ('reserved', C.c_ulong)]

def main():
    z = C.CDLL('/usr/lib/libz.1.dylib')
    z.zlibVersion.restype = C.c_char_p
    version = z.zlibVersion()
    rows = [json.loads(l) for l in (HERE / 'recorded/corpus.jsonl').read_text().splitlines()]
    result = []
    for connection in sorted({r['connection'] for r in rows}):
        s = Stream()
        assert z.inflateInit_(C.byref(s), version, C.sizeof(s)) == 0
        assert z.inflateValidate(C.byref(s), 0) == 0
        for row in (r for r in rows if r['connection'] == connection):
            wire = (EXT / row['wire']).read_bytes()
            src = C.create_string_buffer(wire)
            dst = C.create_string_buffer(row['plain_bytes'] + 1)
            s.next_in = C.addressof(src); s.avail_in = len(wire)
            s.next_out = C.addressof(dst); s.avail_out = len(dst)
            status = z.inflate(C.byref(s), 2)
            made = len(dst) - s.avail_out
            assert status == 0 and s.avail_in == 0 and made == row['plain_bytes']
            assert hashlib.sha256(dst.raw[:made]).hexdigest() == row['plain_sha256']
            assert s.data_type == 128, (row['id'], s.data_type)
            assert s.adler == 1
            result.append({'id': row['id'], 'status': status, 'data_type': s.data_type,
                           'input_remaining': s.avail_in, 'adler_without_validation': s.adler,
                           'first_header': wire[:2].hex() if row['index'] == 0 else None,
                           'trailer': wire[-4:].hex(), 'inflated_bytes': made})
        assert z.inflateEnd(C.byref(s)) == 0
    (HERE / 'recorded/stream-state.jsonl').write_text(''.join(json.dumps(r) + '\n' for r in result))
    (HERE / 'recorded/system-zlib.json').write_text(json.dumps({'version': version.decode(), 'library': '/usr/lib/libz.1.dylib',
        'z_stream_size': C.sizeof(Stream), 'messages': len(result), 'boundary': 'data_type=128: last block ended, not final, zero unused bits',
        'all_adler_without_validation': 1}, indent=2) + '\n')
    print(version.decode(), len(result), 'byte-aligned nonfinal block boundaries')

if __name__ == '__main__':
    main()
