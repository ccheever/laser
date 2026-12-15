"""One Pilot restart per independently constructed Rust map and set."""
import struct


def tests(blob):
    generated=[]
    offset=total=0
    while offset<len(blob):
        n=struct.unpack_from("<I",blob,offset)[0]
        offset+=4
        raw=blob[offset:offset+32*n]
        offset+=32*n
        literal="".join(f"\\x{b:02x}" for b in raw)
        generated.append(f'fn test_la_buckets_{len(generated)}() -> u32:\n\tfacets no_gc, fuel\n\tlet data=b"{literal}"\n\tlet first=la_map_replay(data:, is_set: 0)\n\tif first!=0: return first\n\treturn la_map_replay(data:, is_set: 1)\n')
        total+=n
    assert offset==len(blob)
    return "\n".join(generated),total
