from pathlib import Path
from replay import blob
def take(a):
    n=a.pop(0)
    x=a[:n]
    del a[:n]
    return x
for i,line in enumerate(Path('locations.txt').read_text().splitlines()):
    data=list(map(int,line.split()))
    print(f'pub fn test_cs_walk_spans_{i}() -> bool:')
    print('  facets fuel')
    for name in ['rows','cells','ranges','edges']:
        xs=take(data)
        ty='u64' if name=='cells' else 'u32'
        print(f'  var {name}: FixedArray[{ty}, {max(1,len(xs))}]=fixed_new()')
        if xs:
            print(f'  let raw_{name}={blob(xs)}')
            print(f'  for i in 0..<{len(xs)}: {name}[i]=as_{ty}(raw_{name}.read_u32_le(i*4))')
    root=data.pop(0)
    step=take(data)
    if step:
        print(f'  let step=cs_step_span(root: {root}, rows: rows.as_slice(), cells: cells.as_slice())')
        print(f'  if not cs_walk_location(id: step, rows: rows.as_slice(), cells: cells.as_slice(), expected: {blob(step)}, at: 0): return false')
    expected=take(data)
    assert not data
    print(f'  return cs_walk_span_replay(root: {root}, rows: rows.as_slice(), edit cells: cells.as_mut_slice(), edit ranges: ranges.as_mut_slice(), edit edges: edges.as_mut_slice(), expected: {blob(expected)})')
