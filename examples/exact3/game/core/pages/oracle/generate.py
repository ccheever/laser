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
