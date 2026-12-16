from pathlib import Path
import struct

def trace_tests(source):
    result=Path("oracle/replay.lsrk").read_text()
    for i,group in enumerate(source.strip().split("#\n")[1:]):
        data=bytearray()
        for line in group.strip().splitlines():
            op,key,*values=map(int,line.split())
            ids=values[6:]
            data.extend(struct.pack(">BQBQQQBQQ",op,key,*values[:6],len(ids)))
            for item in ids: data.extend(item.to_bytes(8,"big"))
        literal="".join(f"\\x{b:02x}" for b in data)
        result+=f'\n@export_abi\npub fn test_ses_carrier_trace_{i}() -> bool:\n\treturn ses_c_trace(b"{literal}")\n'
    return result
