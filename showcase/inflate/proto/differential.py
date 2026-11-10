"""Replay frozen connections, then compare strict C with an independent grammar.

Stock adapters report both full-extent nonerror consumption and block-boundary
acceptance: incomplete Z_OK is not advertised as a completed gateway message.
"""
from collections import Counter,defaultdict
import ctypes as c
import hashlib
import json
from pathlib import Path
import random
import sys
from block_oracle import decode as spec,Refusal
from cases import directed
from generated import cases as generated
HERE = Path(__file__).resolve().parent
EXT = HERE.parents[3] / '_src/a0b'
BUILD = HERE.parents[3] / '_src/a1/build'
class State(c.Structure):
    _fields_ = [('history',c.c_ubyte*32768)] + [(x,c.c_uint32) for x in ['have','next','window','header_seen','poisoned']]

class Candidate:
    def __init__(self,path):
        self.lib = c.CDLL(str(path))
        self.lib.laser_gateway_message.argtypes = [c.POINTER(State),c.c_void_p,c.c_size_t,c.c_void_p,c.c_size_t,c.c_void_p,c.c_size_t]
        self.lib.laser_gateway_message.restype = c.c_int64
        self.calls = 0
    def run(self,wire,cap,prior=None,offset=0,fill=0xa5):
        raw = bytearray([fill])*(c.sizeof(State)+64)
        state = State.from_buffer(raw,32)
        if prior is None:
            self.lib.laser_gateway_reset(c.byref(state))
        else:
            c.memmove(c.byref(state),prior,len(prior))
        source = c.create_string_buffer(b'\xc7'*(32+offset)+wire+b'\xc7'*32)
        original_source = source.raw
        output = c.create_string_buffer(b'\xd3'*(32+offset)+bytes([fill])*cap+b'\xd3'*32)
        scratch = c.create_string_buffer(bytes([fill])*(8192+64))
        result = self.lib.laser_gateway_message(c.byref(state),c.addressof(source)+32+offset,len(wire),c.addressof(output)+32+offset,cap,c.addressof(scratch)+32,8192)
        self.calls += 1
        assert source.raw == original_source
        assert output.raw[:32+offset] == b'\xd3'*(32+offset)
        assert output.raw[32+offset+cap:32+offset+cap+32] == b'\xd3'*32
        assert scratch.raw[:32] == bytes([fill])*32 and scratch.raw[8224:8256] == bytes([fill])*32
        assert raw[:32] == bytes([fill])*32 and raw[-32:] == bytes([fill])*32
        history = c.create_string_buffer(32768)
        if result >= 0:
            have = self.lib.laser_gateway_history(c.byref(state),history)
            return result,output.raw[32+offset:32+offset+result],history.raw[:have],bytes(state)
        assert state.poisoned == 1
        retry = self.lib.laser_gateway_message(c.byref(state),None,0,None,0,c.addressof(scratch)+32,8192)
        self.calls += 1
        assert retry < 0 and state.poisoned
        return result,b'',b'',bytes(state)

class Stock:
    def __init__(self,name):
        self.name = name; self.lib = c.CDLL(str(BUILD/f'oracle-{name}.dylib'))
        self.lib.oracle_new.restype = c.c_void_p
        self.lib.oracle_free.argtypes = [c.c_void_p]
        self.lib.oracle_history.argtypes = [c.c_void_p,c.c_void_p]
        self.lib.oracle_decode.argtypes = [c.c_void_p,c.c_void_p,c.c_uint32,c.c_void_p,c.c_uint32,c.c_void_p]
        self.ctx = None
    def reset(self):
        if self.ctx:
            self.lib.oracle_free(self.ctx)
        self.ctx = self.lib.oracle_new()
    def run(self,wire,cap):
        out = c.create_string_buffer(cap); result = (c.c_uint32*3)()
        status = self.lib.oracle_decode(self.ctx,wire,len(wire),out,cap,result)
        hist = c.create_string_buffer(32768)
        n = self.lib.oracle_history(self.ctx,hist)
        return status,result[0],out.raw[:result[1]],hist.raw[:n],result[2]


def main():
    cand = Candidate(BUILD/'proto.dylib')
    stocks = [Stock('ng'),Stock('system')]
    manifest_bytes = (HERE.parent/'gateway-bench/recorded/corpus.jsonl').read_bytes()
    freeze = json.loads((HERE.parent/'gateway-bench/recorded/freeze.json').read_text())
    assert hashlib.sha256(manifest_bytes).hexdigest() == freeze['manifest_sha256']
    rows = [json.loads(l) for l in manifest_bytes.splitlines()]
    contexts = {}; frozen = 0
    for conn in sorted({r['connection'] for r in rows}):
        state,history,window = None,b'',32768
        for stock in stocks:
            stock.reset()
        for row in [r for r in rows if r['connection'] == conn]:
            wire,plain = [(EXT/row[k]).read_bytes() for k in ['wire','plain']]
            for k,data in [('wire',wire),('plain',plain)]:
                assert hashlib.sha256(data).hexdigest() == row[k+'_sha256']
            contexts[row['id']] = (state,history,window)
            expected,newhist,window = spec(wire,len(plain),history,window,state is not None)
            assert expected == plain
            for align in [0,1,7,15,31]:
                for fill in [0,0xa5]:
                    made,out,hist,newstate = cand.run(wire,len(plain),state,align,fill)
                    assert (made,out,hist) == (len(plain),plain,newhist),row['id']
            for stock in stocks:
                status,used,out,hist,boundary = stock.run(wire,len(plain)+1)
                assert status == 0 and used == len(wire) and out == plain and hist == newhist and boundary == 128,(stock.name,row['id'])
            state,history = newstate,newhist
            frozen += 1
    print('Frozen replay:',frozen,'messages; C/spec/zlib-ng/system output and history agree',flush=True)
    classes = Counter(); accepted = Counter(); exceptions = defaultdict(Counter)
    refusal_reasons = Counter(); exception_reasons = defaultdict(Counter)
    examples = {}; stock_stricter = Counter(); rng = random.Random(146763)
    cases = []
    for cls,wire,cap in list(directed())+list(generated()):
        cases.append((cls,wire,cap,None,b'',32768,[]))
    selected = [r for r in rows if r['id'] in ['parity-base-00','parity-base-01','parity-base-02','parity-base-14']]
    for row in selected:
        wire = (EXT/row['wire']).read_bytes(); cap = max(row['plain_bytes']*2+258,65536)
        state,hist,win = contexts[row['id']]
        prefix = [(EXT/r['wire']).read_bytes() for r in rows if r['connection'] == row['connection'] and r['index'] < row['index']]
        for end in range(len(wire)):
            cases.append(('truncation',wire[:end],cap,state,hist,win,prefix))
        # All single-bit flips for small packets; deterministic coverage for READY.
        positions = list(range(len(wire)*8))
        if len(positions) > 4096:
            positions = sorted(rng.sample(positions,4096))
        for bit in positions:
            mutation = bytearray(wire); mutation[bit//8] ^= 1 << (bit%8)
            cases.append(('bit-flip',bytes(mutation),cap,state,hist,win,prefix))
    for index,(cls,wire,cap,state,hist,win,prefix) in enumerate(cases):
        classes[cls] += 1
        try:
            expected,expected_hist,_ = spec(wire,cap,hist,win,state is not None)
            good = True
        except Refusal as error:
            good = False
            reason = str(error)
            refusal_reasons[reason] += 1
        made,out,newhist,_ = cand.run(wire,cap,state,index%32,index%256)
        assert (made >= 0) == good,(cls,index,wire.hex()[:200],made,good)
        if good:
            assert out == expected and newhist == expected_hist,(cls,index)
            accepted[cls] += 1
        for stock in stocks:
            stock.reset()
            for packet in prefix:
                status,used,_,_,_ = stock.run(packet,16777216)
                assert status == 0 and used == len(packet)
            stock_cap = cap+1 if good else cap
            status,used,stock_out,_,boundary = stock.run(wire,stock_cap)
            full = status in [0,1] and used == len(wire)
            if good:
                if cls == 'reserved-distance-unused':
                    assert status == -3
                    stock_stricter[stock.name+'/'+cls] += 1
                else:
                    assert full and stock_out == expected,(cls,index,stock.name,status,used)
            elif full:
                label = 'completed-final-stream' if status == 1 else ('block-boundary' if boundary == 128 else 'nonerror-streaming-prefix')
                exceptions[cls][stock.name+'/'+label] += 1
                exception_reasons[reason][stock.name+'/'+label] += 1
                examples.setdefault(cls,wire.hex()[:256])
        if index%1000 == 0:
            print('Adversarial',index,'/',len(cases),flush=True)
    # Admission before source/destination dereference and persistent poison/reset.
    s = State(); cand.lib.laser_gateway_reset(c.byref(s)); scratch = c.create_string_buffer(8192)
    admission = 0
    for n,cap,tbytes in [(16777217,0,8192),(0,16777217,8192),(0,0,0)]:
        cand.lib.laser_gateway_reset(c.byref(s))
        assert cand.lib.laser_gateway_message(c.byref(s),None,n,None,cap,scratch,tbytes) < 0 and s.poisoned
        admission += 1
    cand.lib.laser_gateway_reset(c.byref(s))
    empty = b'\x78\x9c\0\0\0\xff\xff'
    assert cand.lib.laser_gateway_message(c.byref(s),empty,len(empty),None,0,scratch,8192) == 0 and not s.poisoned
    assert cand.lib.laser_gateway_message(c.byref(s),empty[2:],len(empty)-2,None,0,scratch,8192) == 0 and not s.poisoned
    report = {'frozen_messages':frozen,'frozen_connections':6,'frozen_candidate_calls':1020,
      'adversarial_inputs':len(cases),'candidate_calls_including_poison_retries':cand.calls,
      'admission_tests':admission,'classes':dict(classes),'strict_accepted':dict(accepted),
      'reset_recovery_calls':2,
      'strict_refused_stock_nonerror_full_extent':{k:dict(v) for k,v in exceptions.items()},
      'strict_refusal_reasons':dict(refusal_reasons),
      'stock_acceptance_exception_reasons':{k:dict(v) for k,v in exception_reasons.items()},
      'contract_accepts_stock_refuses':dict(stock_stricter),
      'stock_capacity':'same cap on strict refusals; cap+1 for successful exact-output comparisons',
      'exception_example_hex_prefix':examples,'unexpected_disagreements':0,
      'manifest_sha256':freeze['manifest_sha256'],
      'candidate_sha256':hashlib.sha256((BUILD/'proto.dylib').read_bytes()).hexdigest()}
    (HERE/'recorded/differential.json').write_text(json.dumps(report,indent=2)+'\n')
    print(json.dumps(report,indent=2))

if __name__ == '__main__':
    main()
