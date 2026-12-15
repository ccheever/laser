def same_bits(expr, expected):
    bits=int(expected)
    if bits & 0x7fffffff > 0x7f800000:
        return f'(f32_to_bits({expr})&2147483647)>2139095040'
    return f'f32_to_bits({expr})=={bits}'

def rows(raw):
    yield 'pub fn test_gc_looks_hints() -> bool:'
    yield '\tvar s=gc_looks_default()'
    for name,kind,n in [('rows','u64',60),('order','u32',6),('holes','u32',6),('log','u64',96)]:
        yield f'\tvar {name}: FixedArray[{kind}, {n}]=fixed_new()'
    for line in raw.splitlines():
        if line.startswith('H '):
            _,mode,since,serial,count,size,reset=line.split()
            yield f'\tif not gc_looks_test_present(edit s:, edit rows: rows.as_mut_slice(), edit order: order.as_mut_slice(), edit holes: holes.as_mut_slice(), edit log: log.as_mut_slice(), mode: {mode}): return false'
            yield f'\tif s.serial!={serial} or s.live!={count}: return false'
            yield f'\tlet w{serial}=gc_looks_changes(s:, log: log.as_slice(), since: {since})'
            yield f'\tif w{serial}.count!={size}: return false'
            yield f'\tif (w{serial}.first==GC_LOOKS_NONE)!={str(reset=="1").lower()}: return false'
            i=0
        if line.startswith('R '):
            _,instance,kind,value,searched=line.split()
            yield f'\tif not gc_looks_test_read(edit s:, rows: rows.as_slice(), order: order.as_slice(), log: log.as_slice(), window: w{serial}, i: {i}, instance: {instance}, kind: {kind}, value: {int(value)%2**64}, searched: {int(searched)%2**64}): return false'
            i+=1
    yield '\treturn true'
    curves=['Linear','EaseIn','EaseOut','EaseInOut','Step']
    for i,line in enumerate(raw.splitlines()):
        if line.startswith('T '):
            _,curve,start,ticks,bits,tick,phase,ends,finite,x,y,z,w,ret=line.split()
            yield f'pub fn test_gc_looks_track_{i}() -> bool:'
            yield f'\tvar t=GcTrack(value: -2.5, target: 7.0, start: {start}, phase: GcPhase(bits: {bits}), ticks: {ticks}, curve: GcCurve.{curves[int(curve)]})'
            yield f'\tlet phase=f32_from_bits({phase})'
            yield '\tlet d=gc_track_deadline(t)'
            yield f'\tif gc_track_ends(t)!={ends} or d.finite!={str(finite=="1").lower()}: return false'
            for j,(call,want) in enumerate([
                    (f'gc_track_at(t:, tick: {tick}, phase:)',x),
                    (f'gc_track_at_fraction(t:, tick: {tick}, fraction: phase)',y),
                    (f'gc_track_at_seeded(t:, tick: {tick}, phase:, fault: 1)',z),
                    (f'gc_track_at_seeded(t:, tick: {tick}, phase:, fault: 2)',w)]):
                yield f'\tlet r{j}={call}'
                yield f'\tif r{j}.overflow or not ('+same_bits(f'r{j}.value',want)+'): return false'
            yield f'\tif gc_track_retarget(edit t:, now: {tick}, phase: GcPhase(bits: 32768), target: 1.0, ticks: 3)!=0: return false'
            yield '\treturn '+same_bits('t.value',ret)+f' and t.ticks==3 and t.start=={tick}'
        if line.startswith('O '): want=line.split()[2]
        if line.startswith('K '):
            yield f'pub fn test_gc_looks_ordinal_{i}() -> bool:'
            yield f'\treturn gc_owner_ordered_ordinal(instance: true, key: {line[2:]}, channel: b"hud")=={want}'
        if line.startswith('F '):
            _,curve,tick,value,goal,expected=line.split()
            yield f'pub fn test_gc_looks_track_colour_{i}() -> bool:'
            yield '\tlet phase: f32=0.0'
            yield f'\tlet request=gc_looks_sample_request(start: 2, tick: {tick}, bits: 0, ticks: 4, curve: {curve}, phase:, precise: false, fault: 0)'
            yield f'\treturn gc_looks_sample_field(kind: GcLooksTrackField.Colour, value: {value}, goal: {goal}, request:)=={expected}'
