"""Quick frozen replay; full adversarial differential is differential.py."""
import ctypes as c
import json
from pathlib import Path
HERE = Path(__file__).resolve().parent
EXT = HERE.parents[3] / '_src/a0b'
LIB = HERE.parents[3] / '_src/a1/build/proto.dylib'
class State(c.Structure):
    _fields_ = [('history',c.c_ubyte*32768)] + [(x,c.c_uint32) for x in ['have','next','window','header_seen','poisoned']]
lib = c.CDLL(str(LIB))
lib.laser_gateway_message.argtypes = [c.POINTER(State),c.c_void_p,c.c_size_t,c.c_void_p,c.c_size_t,c.c_void_p,c.c_size_t]
lib.laser_gateway_message.restype = c.c_int64
rows = [json.loads(l) for l in (HERE.parent / 'gateway-bench/recorded/corpus.jsonl').read_text().splitlines()]
for conn in sorted({r['connection'] for r in rows}):
    s = State(); lib.laser_gateway_reset(c.byref(s)); expected = b''
    for r in [r for r in rows if r['connection'] == conn]:
        wire = (EXT/r['wire']).read_bytes(); plain = (EXT/r['plain']).read_bytes()
        out = c.create_string_buffer(len(plain)); t = c.create_string_buffer(8192)
        made = lib.laser_gateway_message(c.byref(s),wire,len(wire),out,len(plain),t,8192)
        assert made == len(plain) and out.raw == plain, (r['id'],made,len(plain))
        expected = (expected+plain)[-s.window:]
        history = c.create_string_buffer(32768)
        have = lib.laser_gateway_history(c.byref(s),history)
        assert history.raw[:have] == expected, r['id']
print('102 messages: output and carried history match frozen originals')
