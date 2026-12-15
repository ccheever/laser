"""Turn recorded calls into ordered tests, one per stream or stateless group."""
import sys
i = 0
def begin():
    global i
    if i:
        print('  return true')
    i += 1
    print(f'pub fn test_crypto_vector_{i}() -> bool:\n  facets no_gc, fuel')
    print('  var state: FixedArray[u32,33]=fixed_new()')
    print('  var dst: FixedArray[u8,256]=fixed_new()')
for line in sys.stdin:
    op, *args = line.split()
    if op in ('new', 'keyed'):
        begin()
        call = (f'new(seed: {args[0]},label: {args[1]}' if op == 'new' else
                f'keyed(key: {args[0]},nonce: {args[1]},counter: {args[2]}')
        print(f'  if not crypto_{call},edit state: state.as_mut_slice()): return false')
    elif op=='fill':
        n,want=args
        print('  if true:\n    let d=dst.as_mut_slice()')
        print(f'    if not crypto_fill(edit state: state.as_mut_slice(),edit dst: d.take_mut({n})): return false')
        print(f'  if not crypto_bytes(a: dst.as_slice(),b: {want}): return false')
    elif op=='digest':
        bits,data,want=args
        if bits=='256': begin()
        print(f'  if crypto_digest(sha: {bits},data: {data},edit dst: dst.as_mut_slice())!={int(bits)//8}: return false')
        print(f'  if not crypto_bytes(a: dst.as_slice(),b: {want}): return false')
        # The same digest from parts: all of it as the last part, and its
        # whole 128-byte blocks first.
        size = (len(data) - 3) // 4
        for cut in sorted({0, size // 128 * 128}):
            print(f'  if not crypto_split_is(sha: {bits},cut: {cut},data: {data},want: {want}): return false')
    elif op=='last':
        # A digest continued from a state after `before` bytes.
        begin()
        bits,before,h,data,want=args
        print(f'  if not crypto_last_is(sha: {bits},before: {before},h: {h},data: {data},want: {want}): return false')
    elif op=='uuid':
        print(f'  if not crypto_uuid_is(bytes: {args[0]},expected: {args[1]}): return false')
    else:
        raise ValueError(op)
print('  return true')
