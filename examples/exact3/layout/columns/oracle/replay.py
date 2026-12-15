"""Generate one independent laser test per bounded frame of the real trace."""
import struct

def tests(directory):
    source = []
    names = []
    for path in sorted(directory.iterdir()):
        data = path.read_bytes()
        offset = 0
        while offset < len(data):
            size = 4 * struct.unpack_from('<I', data, offset)[0]
            offset += 4
            frame = data[offset:offset+size]
            offset += size
            if size > 16000 and path.name != 'a_cut_at_the_depth_boundary':
                continue
            literal = ''.join(f'\\x{b:02x}' for b in frame)
            name = f'test_lc_frame_{len(source)}'
            names.append((name,path.name,size))
            source.append(f'fn {name}() -> u32:\n\tfacets no_gc, fuel\n\treturn lc_replay(data: b"{literal}")\n')
            if 'removed' in path.name:
                break
    return '\n'.join(source), names
