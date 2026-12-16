import pathlib
import struct

def groups(data):
    start=at=0
    while at<len(data):
        size=struct.unpack_from('<I',data,at)[0]+4
        if at>start and at-start+size>14000:
            yield data[start:at]
            start=at
        at+=size
    assert at==len(data)
    yield data[start:]

def cases(data):
    text='\npub fn test_vm_leaves() -> bool:\n'
    for line in pathlib.Path('oracle/leaves.txt').read_text().splitlines():
        a,b,x,y,want=line.split()
        text+=f'\tif vm_equal_leaf(a: {a}, b: {b}, x: {x}, y: {y})!={want}: return false\n'
    text+='\treturn true\n'
    for i,group in enumerate(groups(data)):
        literal=''.join(f'\\x{v:02x}' for v in group)
        text+=f'\npub fn test_vm_group_{i}() -> u32:\n\treturn vm_batch(b"{literal}")\n'
    return text
