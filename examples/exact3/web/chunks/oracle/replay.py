from pathlib import Path
import sys

def literal(data):
    return 'b"' + ''.join(chr(c) if 32<=c<127 and c not in (34,92) else f'\\x{c:02x}' for c in data) + '"'

def ratchets():
    head, *rows = Path("oracle/ratchets.txt").read_text().splitlines()
    context, hoist, ratio, spec = head.split()
    print("pub fn test_web_chunks_constants() -> bool:")
    print(f'\treturn WEB_CONTEXT.len=={len(context)} and WEB_CONTEXT.eq_at(0,b"{context}") and WEB_HOIST_THRESHOLD_BYTES=={hoist} and WEB_MAX_BODY_SPAN_RATIO_PERCENT=={ratio} and WEB_MAX_SPECIALIZED_BODY_BYTES=={spec}')
    for i, line in enumerate(rows):
        chunk, rc, *args = map(int,line.split())
        flags, sizes = bytes(args[4::2]), args[5::2]
        print(f"pub fn test_web_chunks_ratio_{i}() -> bool:")
        print(f"\tvar sizes: FixedArray[u64,{max(1,len(sizes))}]=fixed_new()")
        print("\tvar err: FixedArray[u64,4]=fixed_new()")
        for j, v in enumerate(sizes):
            print(f"\tsizes[{j}]={v}")
        print(f"\tlet rc=web_check_chunk_ratchets(chunk: {chunk}, nested: {literal(flags)}, sizes: sizes.as_slice().take({len(sizes)}), edit error: err.as_mut_slice())")
        print(f"\treturn rc=={rc}" + ''.join(f' and err[{j}]=={v}' for j,v in enumerate(args[:4])))
    print(Path("oracle/ratchets.lsrk").read_text())

if __name__ == "__main__":
    ratchets()
