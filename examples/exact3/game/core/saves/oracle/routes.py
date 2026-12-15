from pathlib import Path
from collections import defaultdict


def routes():
    print(Path(__file__).with_name('route_tests.lsrk').read_text())
    groups=defaultdict(list)
    labels=[]
    for row in Path('routes.tsv').read_text().splitlines():
        op, rest=row.split(' ',1)
        if op=='label':
            print(f'pub fn test_gc_saves_label_{len(labels)}() -> bool:')
            print('\tvar dst: FixedArray[u8, 10]=fixed_new()')
            print(f'\tlet n=gc_saves_label(kind: {len(labels)}, edit dst: dst.as_mut_slice())')
            print(f'\treturn n=={len(rest)} and dst.as_slice().eq_at(0, b"{rest}")')
            labels.append(rest)
        elif op=='same':
            print('pub fn test_gc_saves_same_build() -> bool:')
            print('\tlet a=gc_saves_adopt(inspected: true, accepted: true, logic: 101, content: 1, candidate_logic: 101, candidate_content: 1)')
            print('\tvar counts: FixedArray[u64, 1]=fixed_new()')
            print(f'\treturn a.known and a.action==2 and gc_saves_outcome(changed: a.changed, saved: b"", current: b"", counters: counts.as_slice())=={labels.index(rest)}')
        elif op=='refuse':
            x,y,known,changed,reason=rest.split(' ',4)
            args=f'logic: 101, content: 1, candidate_logic: {x}, candidate_content: {y}'
            print(f'pub fn test_gc_saves_refusal_{x}() -> bool:')
            print(f'\tlet a=gc_saves_adopt(inspected: true, accepted: false, {args})')
            print('\tvar dst: FixedArray[u8, 256]=fixed_new()')
            print(f'\tlet n=gc_saves_refusal({args}, edit dst: dst.as_mut_slice())')
            print(f'\treturn a.action==1 and a.known=={str(known=="1").lower()} and a.changed=={str(changed=="1").lower()} and n=={len(reason)} and dst.as_slice().eq_at(0, b"{reason}")')
        elif op=='invalid':
            assert rest=='0 0'
            print('pub fn test_gc_saves_unreadable() -> bool:')
            print('\tlet a=gc_saves_adopt(inspected: false, accepted: false, logic: 0, content: 0, candidate_logic: 101, candidate_content: 1)')
            print('\treturn a.action==0 and not a.known and not a.changed')
        else:
            current,old,accepted,target,edges,listed=rest.split(' ')
            groups[op,edges,listed].append((current,old,accepted,target))
    for i, ((chain,edges,listed),cases) in enumerate(groups.items()):
        print(f'pub fn test_gc_saves_route_{i}() -> bool:')
        print('\tvar edges: FixedArray[u64, 12]=fixed_new()')
        print('\tvar paths: FixedArray[u64, 6]=fixed_new()')
        print('\tvar route: FixedArray[u32, 3]=fixed_new()')
        fields=edges.split(',')
        for j,x in enumerate(fields):
            print(f'\tedges[{2*j}]={x}\n\tedges[{2*j+1}]=1')
        print(f'\tlet status=gc_saves_test_route(chain: {str(chain=="1").lower()}, edges: edges.as_slice().take({2*len(fields)}), edit paths: paths.as_mut_slice(), edit route: route.as_mut_slice())')
        names=listed.split(',') if listed else []
        print(f'\tif status%100!={len(names)}: return false')
        for j,x in enumerate(names):
            print(f'\tif paths[{2*j}]!={x}: return false')
        print(f'\tlet sources=paths.as_slice().take({2*len(names)})')
        for current,old,accepted,target in cases:
            print(f'\tif gc_saves_accepts(paths: sources, invalid: status>=100, logic: {old}, content: 1, current_logic: {current}, current_content: 1, build_logic: 103, build_content: 1)!={str(accepted=="1").lower()}: return false')
            print(f'\tif (gc_saves_target(paths: sources, logic: {old}, content: 1, invalid: status>=100)!=0)!={str(target=="103").lower()}: return false')
        print('\treturn true')
