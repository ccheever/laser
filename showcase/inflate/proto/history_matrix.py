"""Directed ring-wrap, advertised-window, history/output-crossing and cap matrix."""
import ctypes as c
import hashlib
import json
from block_oracle import decode as spec,Refusal
from cases import Writer,fixed
from differential import Candidate,Stock,State,HERE,BUILD
from guard import Guard

def stored(data,window):
    cmf = ((window.bit_length()-1-8)<<4)|8
    flg = next(x for x in range(32) if (cmf*256+x)%31 == 0)
    w = Writer()
    for start in range(0,len(data),65535):
        part = data[start:start+65535]
        w.put(0,3); w.align(); w.put(len(part),16); w.put(len(part)^65535,16)
        for x in part:
            w.put(x,8)
    w.flush()
    return bytes([cmf,flg])+w.bytes()

def main():
    cand = Candidate(BUILD/'proto.dylib'); stocks = [Stock('ng'),Stock('system')]
    cases,accepted,guards = 0,0,0
    table = (c.c_uint32*2048)()
    for window in [256,512,1024,4096,32768]:
        initial = bytes(i%251 for i in range(window-5))
        bump = bytes(90+i for i in range(15))
        packets = [stored(initial,window),fixed(list(bump))[2:]]
        prior,history = None,b''
        for packet in packets:
            expected,history,_ = spec(packet,65536,history,window,prior is not None)
            made,out,hist,prior = cand.run(packet,len(expected),prior)
            assert out == expected and hist == history
        s = State.from_buffer_copy(prior)
        assert s.have == window and s.next == 10,(window,s.have,s.next)
        for dist in [1,2,3,7,8,9,15,16,17,255,256,257,511,512,4095,4096,32767,32768]:
            for prefix in [0,1,7,16,257]:
                for length in [3,7,8,9,15,16,17,257,258]:
                    packet = fixed([65]*prefix+[(length,dist)])[2:]
                    for cap in [prefix+length-1,prefix+length,prefix+length+512]:
                        cases += 1
                        try:
                            expected,eh,_ = spec(packet,cap,history,window,True)
                            good = True
                        except Refusal:
                            good = False
                        made,out,hist,_ = cand.run(packet,cap,prior,cases%32,cases%256)
                        assert (made >= 0) == good,(window,dist,prefix,length,cap)
                        if good:
                            accepted += 1
                            assert out == expected and hist == eh
                            for stock in stocks:
                                stock.reset()
                                for p in packets:
                                    status,used,_,_,_ = stock.run(p,65536)
                                    assert status == 0 and used == len(p)
                                status,used,so,sh,boundary = stock.run(packet,cap+1)
                                # Stock allocates its default 32 KiB window even
                                # when CINFO advertises less. Compare the logical
                                # suffix admitted by the gateway contract.
                                assert status == 0 and used == len(packet) and so == expected and sh[-window:] == eh and boundary == 128,(stock.name,window,dist,prefix,length,cap,status,used,len(sh),len(eh),boundary)
                        if cases%17 == 0:
                            src,dst = Guard(len(packet),True),Guard(cap,True)
                            c.memmove(src.ptr,packet,len(packet)); state = State.from_buffer_copy(prior)
                            result = cand.lib.laser_gateway_message(c.byref(state),src.ptr,len(packet),dst.ptr,cap,table,8192)
                            assert (result >= 0) == good
                            if good:
                                assert c.string_at(dst.ptr,result) == expected
                            src.close(); dst.close(); guards += 1
        print('History window',window,'complete',flush=True)
    result = {'inputs':cases,'strict_accepted':accepted,'strict_refused':cases-accepted,
      'stock_output_and_history_comparisons':accepted*2,'guard_calls':guards,
      'candidate_calls_including_poison_retries':cand.calls,'unexpected_disagreements':0,
      'candidate_sha256':hashlib.sha256((BUILD/'proto.dylib').read_bytes()).hexdigest()}
    (HERE/'recorded/history-matrix.json').write_text(json.dumps(result,indent=2)+'\n')
    print(result)

if __name__ == '__main__':
    main()
