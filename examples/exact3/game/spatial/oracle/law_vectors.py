from pathlib import Path
import struct,sys
root=Path(sys.argv[1])
def literal(data):return 'b"'+''.join('\\x%02x'%b for b in data)+'"'
data=b''.join((root/key).read_bytes() for key in ('all','masked','marks'))
assert len(data)>=56 and data[:20]!=data[20:40]
print('pub fn test_space_law_layers() -> u32:\n\tfacets no_gc\n\treturn game_space_layer_cases(data: '+literal(data)+')')
for kind,n in [('batch',3),('edges',6)]:
    files=sorted(root.glob(kind+'-*'))
    # The zero-k panic happens before its first comparison.
    assert len(files)==n,(kind,files)
    for i,file in enumerate(files):
        data=file.read_bytes()
        assert data
        print(f'pub fn test_space_law_{kind}_{i}() -> u32:\n\tfacets no_gc\n\treturn game_space_law_observations(data: {literal(data)})')
