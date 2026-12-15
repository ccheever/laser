from pathlib import Path
lines=Path('extents.txt').read_text().splitlines()
assert lines
print("""fn cs_view_suffix(kinds: Slice[u8], expected: u32) -> bool:
  facets fuel
  var a: FixedArray[u32, 5808]=fixed_new()
  for i in 0..<kinds.len: a[i*11]=as_u32(kinds[i])-48
  return cs_view_end(tokens: a.as_slice().take(kinds.len*11), pos: kinds.len)==expected
""")
for i,line in enumerate(lines):
    kinds,expected=line.split()
    if i%16==0:
        print(f'pub fn test_cs_view_extent_{i}() -> bool:')
    print(f'  if not cs_view_suffix(kinds: b"{kinds}", expected: {expected}): return false')
    if i%16==15 or i==len(lines)-1: print('  return true')
