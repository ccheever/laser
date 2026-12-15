import struct

def encode(data):
    words=iter(map(int,data))
    def take(n):
        return [next(words) for _ in range(n)]
    result=bytearray(struct.pack("<12I",*take(12)))
    def packed():
        n=next(words)
        result.extend([n,*take(n)])
    packed()
    refused=next(words)
    result.append(refused)
    if not refused:
        result.extend(struct.pack("<27I",*take(27)))
        packed()
        packed()
    n=next(words)
    result.extend(struct.pack("<I",n))
    result.extend(take(n))
    assert not list(words)
    return result

def tests(rows):
    for i in range(0,len(rows),8):
        values=b"".join(rows[i:i+8])
        b="".join(f"\\x{x:02x}" for x in values)
        yield f'pub fn test_gv_profile_{i}() -> bool:\n\treturn gv_test_profiles(b"{b}")\n'
