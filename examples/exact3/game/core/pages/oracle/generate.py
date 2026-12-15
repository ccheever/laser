from pathlib import Path
for line in Path('registration.txt').read_text().splitlines():
    case, ok = line.split()
    listed, content, n = int(case!='1'), int(case=='3'), 1+int(case=='2')
    expected = n if ok=='true' else int(case=='2')
    print(f'''pub fn test_gc_pages_validation_{case}() -> bool:
	var a: FixedArray[u64, 2]=fixed_new()
	a[0]=42
	a[1]=42
	let ids=a.as_slice()
	return gc_registration_paged(listed: ids.take({listed}), content: ids.take({content}), declared: ids.take({n}))=={expected}''')
data = Path('index.bin').read_bytes()
assert len(data)==6*2736
for i in range(6):
    encoded = ''.join(f'\\x{x:02x}' for x in data[2736*i:2736*(i+1)])
    print(f'pub fn test_gc_pages_index_{i}() -> u32:\n\treturn gc_pages_trace(b"{encoded}")')
data=Path('maps.bin').read_bytes()
for i in range(8):
    n=int.from_bytes(data[:4],'little')
    encoded=''.join(f'\\x{x:02x}' for x in data[4:4+n])
    data=data[4+n:]
    print(f'pub fn test_gc_pages_map_{i}() -> u32:\n\treturn gc_pages_map_trace(b: b"{encoded}", set_only: {str(bool(i%2)).lower()})')
assert not data
trace = ''.join(f'\\x{x:02x}' for x in Path('order.bin').read_bytes())
print(f'pub fn test_gc_pages_order() -> u32:\n\treturn gc_pages_call_order(b"{trace}")')
