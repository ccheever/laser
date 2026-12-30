"""Supplemental ABI-correct replay of the frozen tests. See README.md.

The original checker.py is preserved unchanged. Only slice lengths/capacity use
c_size_t here, matching the generated macOS header; expected outcomes are frozen.
"""
import gzip
import argparse,ctypes,json,subprocess,sys
from pathlib import Path

def worker(phase,path):
    data=json.loads(gzip.decompress((Path(__file__).parent/f'outcomes{phase}.json.gz').read_bytes()))
    lib=ctypes.CDLL(str(Path(path).resolve()))
    P=ctypes.c_void_p; U=ctypes.c_uint32; S=ctypes.c_size_t
    signatures={'json_parse':([P,P,S],U),'json_parse_range':([P,P,S,U,U],U),'json_root':([P],U),'json_kind':([P,U],U),'json_len':([P,U],U),'json_write':([P,U,P],U),'json_copy':([P,P,S],U),'json_end':([P],None),'json_end_out':([P],None),'probe':([P,S,U],U)}
    for name,(args,result) in signatures.items():
        f=getattr(lib,name);f.argtypes=args;f.restype=result
    count=0
    for row in data['scanner_cases']:
        raw=bytes.fromhex(row['text_hex']);buf=ctypes.create_string_buffer(raw,len(raw)+1)
        got=lib.probe(buf,len(raw),row['start'])
        assert got==row['expect'],f'scanner case {count}'
        assert bytes(buf)[:len(raw)]==raw,f'input mutation {count}'
        count+=1
    for family in ['parse_cases','incumbent_cases']:
        for row in data[family]:
            doc=ctypes.create_string_buffer(256);out=ctypes.create_string_buffer(256)
            raw=bytes.fromhex(row['text_hex']);buf=ctypes.create_string_buffer(raw,len(raw)+1)
            try:
                # Seed every call with an existing allocation, including failing calls.
                seed=b'{"old":[1,2]}'; assert lib.json_parse(doc,seed,len(seed))==0,'prefill failed'
                got=lib.json_parse_range(doc,buf,len(raw),row['start'],row['limit']) if family=='parse_cases' else lib.json_parse(doc,buf,len(raw))
                want=row['expect']; assert (got!=0 if want['result']=='nonzero' else got==want['result']),row.get('id','incumbent')
                v=lib.json_root(doc)
                if want.get('root_none'): assert v==0xffffffff,'failed parse retained root'
                else:
                    assert v!=0xffffffff and lib.json_kind(doc,v)==want['kind'],'root kind'
                    assert lib.json_len(doc,v)==want['length'],'root length'
                    n=lib.json_write(doc,v,out);expected=bytes.fromhex(want['output_hex'])
                    assert n==len(expected),'serialized length'
                    target=ctypes.create_string_buffer(n+1)
                    assert lib.json_copy(out,target,n)==n and bytes(target)[:n]==expected,'serialized bytes'
                assert bytes(buf)[:len(raw)]==raw,'parser input mutation'
            finally:lib.json_end_out(out);lib.json_end(doc)
            count+=1
    print(json.dumps({'phase':phase,'checks':count,'passed':True}))

def main():
    p=argparse.ArgumentParser();p.add_argument('--phase',type=int,choices=[1,2],required=True);p.add_argument('library');p.add_argument('--worker',action='store_true');a=p.parse_args()
    if a.worker:return worker(a.phase,a.library)
    try:
        r=subprocess.run([sys.executable,'-B',__file__,'--phase',str(a.phase),'--worker',a.library],capture_output=True,text=True,timeout=30)
        if r.returncode:print(json.dumps({'phase':a.phase,'passed':False,'worker_status':r.returncode,'detail':r.stderr[-1600:]}));return 1
        print(r.stdout.strip());return 0
    except subprocess.TimeoutExpired:print(json.dumps({'phase':a.phase,'passed':False,'timeout_seconds':30}));return 1
if __name__=='__main__':sys.exit(main())
