"""The ten changed versions of each hand-in. For each: the kind (number in mistakes.md, or + for one of my own), the input, what it breaks,
the change in words, and the change itself. Run: python3 mutants.py [HAND[/NAME] ...]"""
import struct, sys
from trial import trial


def P(i, a, b, pool=''):
    return (b'\1\0'+struct.pack('<BII', i, a, b)+bytes.fromhex(pool)).hex()


CYCLE = 'set:000001_100105_110009'
M = {}

# ---------------------------------------------------------------- hand-in 1
M[1] = [
 ('m01', '1', ['pull:0:01'], 'a', 'pull reads the two bytes of the count first and tests once, for count and table together',
  [('''    let Some((&count, rest)) = input.split_first_chunk::<2>() else {
        return -5;
    };
    let size = 9 * usize::from(u16::from_le_bytes(count));
    let Some((table, pool)) = rest.split_at_checked(size) else {
        return -5;
    };
''', '''    // SAFETY: an input starts with the two bytes of its count.
    let count = unsafe { input.as_ptr().cast::<[u8; 2]>().read() };
    let size = 9 * usize::from(u16::from_le_bytes(count));
    let Some((table, pool)) = input.get(2..2 + size).zip(input.get(2 + size..)) else {
        return -5;
    };
''')]),
 ('m02', '4', ['pull:1:'+P(0, 0, 1, '41')], 'a', 'ds_pull ends the printed text with a zero byte',
  [('''    pull(s, unsafe { readable(p, n) }, unsafe { writable(q, cap) })
''', '''    let printed = pull(s, unsafe { readable(p, n) }, unsafe { writable(q, cap) });
    if printed > 0 {
        // SAFETY: q has room for the strips. A zero ends the text.
        unsafe { q.add(printed as usize).write(0) };
    }
    printed
''')]),
 ('m03', '+', ['pull:1:'+P(0, 0, 2, '4141')], 'a', 'ds_pull takes n for the length of q, not cap',
  [('unsafe { writable(q, cap) })', 'unsafe { writable(q, n) })')]),
 ('m04', '5', ['pull:1:'+P(0, 0, 1, '00')], 'b', 'print adds with + (the complement of the tint goes over 255)',
  [('u = u.wrapping_add(mixed);', 'u += mixed;')]),
 ('m05', '6', ['set:100001', 'dip:3'], 'b', 'dip asserts that no other shuttle has reached the same pot',
  [('''            let end = walk(&entry, start, entry[shuttle][HOPS]);
''', '''            let end = walk(&entry, start, entry[shuttle][HOPS]);
            assert_eq!(state[pot_at(end)][TINT], entry[pot_at(end)][TINT], "two shuttles at one pot");
''')]),
 ('m06', '7', ['pull:0:000012'], 'b', 'pull divides the pool by the number of strips, for a mean',
  [('''    let (descriptors, _) = table.as_chunks::<9>();
''', '''    let (descriptors, _) = table.as_chunks::<9>();
    let _mean = pool.len() / descriptors.len();
''')]),
 ('m07', '8', ['pull:0:'+P(0, 0, 0)], 'c', 'pull skips an empty strip before it goes on to the next descriptor',
  [('''    for descriptor in descriptors {
        let (shuttle, offset, length) = fields(descriptor);
        let Some(ink)''', '''    let mut left = descriptors;
    while let Some((descriptor, later)) = left.split_first() {
        let (shuttle, offset, length) = fields(descriptor);
        if length == 0 {
            continue; // nothing to print
        }
        left = later;
        let Some(ink)''')]),
 ('m08', '9', [CYCLE, 'dip:1'], 'c', 'walk moves until the pot points to itself, not hops times',
  [('    for _ in 0..hops {\n', '    while hops > 0 && state[pot_at(pot)][NEXT] != pot {\n')]),
 ('m09', '10', ['set:zeros*65538'], 'c', 'set checks the triples with a cursor of 16 bits that wraps',
  [('''    for &[tag, pot, value] in triples {
        if tag > 47 {
''', '''    let mut at = 0_u16;
    while usize::from(at) < input.len() {
        let [tag, pot, value] = triples.get(usize::from(at) / 3).copied().unwrap_or_default();
        at = at.wrapping_add(3);
        if tag > 47 {
''')]),
 ('m10', '+', ['set:101F00', 'dip:0'], 'c', 'dip first brings all pots into range, by a helper with a loop (>= in place of >) that for_each gets by name',
  [('''    let entry = *state;
''', '''    /// Keeps the number of a pot below 32.
    fn reduce(pair: &mut [u8; 2]) {
        while pair[0] >= 31 {
            pair[0] %= 32;
        }
    }
    state.iter_mut().for_each(reduce);
    let entry = *state;
''')]),
]

# ---------------------------------------------------------------- hand-in 2
M[2] = [
 ('m01', '1', ['pull:0:01'], 'a', 'ds_pull always takes at least the two bytes of the count from p',
  [('''        unsafe { core::slice::from_raw_parts(p, n as usize) }
    };
    let output''', '''        unsafe { core::slice::from_raw_parts(p, (n as usize).max(2)) }
    };
    let output''')]),
 ('m02', '4', ['pull:1:'+P(0, 0, 1, '41')], 'a', 'ds_pull ends the printed text with a zero byte',
  [('''    printer::pull(state, input, output)
''', '''    let printed = printer::pull(state, input, output);
    if printed > 0 {
        // SAFETY: q has room for the strips. A zero ends the text.
        unsafe { q.add(printed as usize).write(0) };
    }
    printed
''')]),
 ('m03', '+', ['pull:1:'+P(0, 0, 2, '4141')], 'a', 'ds_pull takes n for the length of q, not cap',
  [('from_raw_parts_mut(q, cap as usize)', 'from_raw_parts_mut(q, n as usize)')]),
 ('m04', '+', ['dip:0xFFFF'], 'a', 'the state is one pair too long, 49 in place of 48',
  [('pub type State = [[u8; 2]; 48];', 'pub type State = [[u8; 2]; 49];')]),
 ('m05', '5', ['pull:1:'+P(0, 0, 1, '00')], 'b', 'print adds with + (the complement of the tint goes over 255)',
  [('rest = rest.wrapping_add(mix);', 'rest += mix;')]),
 ('m06', '6', ['set:100001', 'dip:3'], 'b', 'dip asserts that no other shuttle has reached the same pot',
  [('''                let to = follow(&before, from, hops);
''', '''                let to = follow(&before, from, hops);
                assert_eq!(state[pot(to)][1], before[pot(to)][1], "two shuttles at one pot");
''')]),
 ('m07', '7', ['pull:0:000012'], 'b', 'pull divides the pool by the number of strips, for a mean',
  [('''        let (descriptors, _) = table.as_chunks::<9>();
''', '''        let (descriptors, _) = table.as_chunks::<9>();
        let _mean = pool.len() / descriptors.len();
''')]),
 ('m08', '8', ['pull:0:'+P(0, 0, 0)], 'c', 'pull skips an empty strip before it goes on to the next descriptor',
  [('''        for descriptor in descriptors {
            let (number, offset, length) = parts(descriptor);
            // Neither''', '''        let mut left = descriptors;
        while let Some((descriptor, later)) = left.split_first() {
            let (number, offset, length) = parts(descriptor);
            if length == 0 {
                continue; // nothing to print
            }
            left = later;
            // Neither''')]),
 ('m09', '9', [CYCLE, 'dip:1'], 'c', 'follow moves until the pot points to itself, not hops times',
  [('        for _ in 0..hops {\n', '        while hops > 0 && state[pot(at)][0] != at {\n')]),
 ('m10', '10', ['set:zeros*65538'], 'c', 'set checks the triples with a cursor of 16 bits that wraps',
  [('''        for &[tag, pot, value] in triples {
            if tag > 47 {
''', '''        let mut at = 0_u16;
        while usize::from(at) < input.len() {
            let [tag, pot, value] = triples.get(usize::from(at) / 3).copied().unwrap_or_default();
            at = at.wrapping_add(3);
            if tag > 47 {
''')]),
]

# ---------------------------------------------------------------- hand-in 3
M[3] = [
 ('m01', '1', ['pull:0:01'], 'b', 'pull leaves out the test for n < 2, as n < 2 + 9k seems to cover it',
  [('''        if p.len() < 2 {
            return -5;
        }
''', '')]),
 ('m02', '4', ['pull:1:'+P(0, 0, 1, '41')], 'a', 'ds_pull ends the printed text with a zero byte',
  [('''    dye::pull(borrow_state(s), borrow_input(p, n), borrow_output(q, cap))
''', '''    let printed = dye::pull(borrow_state(s), borrow_input(p, n), borrow_output(q, cap));
    if printed > 0 {
        unsafe { *q.add(printed as usize) = 0; }
    }
    printed
''')]),
 ('m03', '+', ['pull:1:'+P(0, 0, 2, '4141')], 'a', 'ds_pull takes n for the length of q, not cap',
  [('borrow_output(q, cap))', 'borrow_output(q, n))')]),
 ('m04', '5', ['pull:1:'+P(0, 0, 1, '00')], 'b', 'print adds with a check and unwraps (the complement of the tint goes over 255)',
  [('u = u.wrapping_add(e);', 'u = u.checked_add(e).unwrap();')]),
 ('m05', '6', ['set:100001', 'dip:3'], 'b', 'dip asserts that no other shuttle has reached the same pot',
  [('''                let ink = 33 + 2 * (to % 32) as usize;
''', '''                let ink = 33 + 2 * (to % 32) as usize;
                assert!(s[ink] == old[(to % 32) as usize]);
''')]),
 ('m06', '7', ['pull:0:000012'], 'b', 'pull divides the pool by the number of strips, for a mean',
  [('''        let mut total: usize = 0;
''', '''        let mean = pool.len() / k;
        let mut total: usize = 0;
''')]),
 ('m07', '8', ['pull:0:'+P(0, 0, 0)], 'c', 'pull skips an empty strip before it goes on to the next descriptor',
  [('''            let pot = s[at];
''', '''            if len == 0 {
                continue; // nothing to print
            }
            let pot = s[at];
''')]),
 ('m08', '9', [CYCLE, 'dip:1'], 'c', 'walk moves until the pot points to itself, not hops times',
  [('''        while left > 0
            decreases left,
        {
            pot = s[32 + 2 * (pot % 32) as usize];
            left = left - 1;
        }
''', '''        while left > 0 && s[32 + 2 * (pot % 32) as usize] != pot
            decreases left,
        {
            pot = s[32 + 2 * (pot % 32) as usize];
        }
''')]),
 ('m09', '10', ['set:zeros*65538'], 'c', 'set checks the triples with a cursor of 16 bits that wraps',
  [('''        let mut d = p;
        while d.len() >= 3
            decreases d.len(),
        {
            if d[0] > 47 {
                return -2;
            }
            if d[1] > 31 {
                return -3;
            }
            if d[0] < 16 && d[2] > 7 {
                return -4;
            }
            d = &d[3..];
        }
''', '''        let mut at: u16 = 0;
        while (at as usize) < p.len()
            decreases p.len() - at,
        {
            let i = at as usize;
            if i + 2 < p.len() {
                if p[i] > 47 {
                    return -2;
                }
                if p[i + 1] > 31 {
                    return -3;
                }
                if p[i] < 16 && p[i + 2] > 7 {
                    return -4;
                }
            }
            at = at.wrapping_add(3);
        }
''')]),
 ('m10', '+', ['dip:1', 'dip:0'], 'c', 'dip returns early if no bit of the mask is set, and looks for one in a range whose end is forgotten (0.. for 0..16)',
  [('''        let mut old = [0u8; 32];
''', '''        // No shuttle selected, nothing to do.
        if !(0u32..).any(|i: u32| -> (r: bool) { mask >> (i % 16) & 1 == 1 }) {
            return;
        }
        let mut old = [0u8; 32];
''')]),
]

# ---------------------------------------------------------------- hand-in 4
M[4] = [
 ('m01', '1', ['pull:0:01'], 'a', 'ds_pull returns early for a count of zero, and reads its two bytes before any test of n',
  [('''    let output = if cap == 0''', '''    // No strips, nothing to do.
    if unsafe { p.read() | p.add(1).read() } == 0 {
        return 0;
    }
    let output = if cap == 0''')]),
 ('m02', '4', ['pull:1:'+P(0, 0, 1, '41')], 'a', 'ds_pull ends the printed text with a zero byte',
  [('''    printer::pull(state, input, output)
''', '''    let printed = printer::pull(state, input, output);
    if printed > 0 {
        // SAFETY: q has room for the strips. A zero ends the text.
        unsafe { q.add(printed as usize).write(0) };
    }
    printed
''')]),
 ('m03', '+', ['pull:1:'+P(0, 0, 2, '4141')], 'a', 'ds_pull takes n for the length of q, not cap',
  [('from_raw_parts_mut(q, cap as usize)', 'from_raw_parts_mut(q, n as usize)')]),
 ('m04', '5', ['pull:1:'+P(0, 0, 1, 'FF')], 'b', 'print adds the printed byte with +',
  [('tint = tint.wrapping_add(one).wrapping_add(*printed);', 'tint = tint.wrapping_add(one) + *printed;')]),
 ('m05', '6', ['set:100001', 'dip:3'], 'b', 'dip asserts that no other shuttle has reached the same pot',
  [('''            let to = destination(&old, i);
''', '''            let to = destination(&old, i);
            assert_eq!(state[pot(to) + 1], old[pot(to) + 1], "two shuttles at one pot");
''')]),
 ('m06', '7', ['pull:0:000012'], 'b', 'pull divides the pool by the number of strips, for a mean',
  [('''        let (descriptors, _) = table.as_chunks::<9>();
''', '''        let (descriptors, _) = table.as_chunks::<9>();
        let _mean = pool.len() / count;
''')]),
 ('m07', '8', ['pull:0:'+P(0, 0, 0)], 'c', 'pull skips an empty strip before it goes on to the next descriptor',
  [('''        for descriptor in descriptors {
            let (i, offset, length) = fields(descriptor);
            // The first''', '''        let mut left = descriptors;
        while let Some((descriptor, next)) = left.split_first() {
            let (i, offset, length) = fields(descriptor);
            if length == 0 {
                continue; // nothing to print
            }
            left = next;
            // The first''')]),
 ('m08', '9', [CYCLE, 'dip:1'], 'c', 'destination moves until the pot points to itself, not hops times',
  [('        for _ in 0..state[shuttle(i) + 1] {\n', '        while state[shuttle(i) + 1] > 0 && state[pot(at)] != at {\n')]),
 ('m09', '10', ['set:zeros*65538'], 'c', 'set checks the triples with a cursor of 16 bits that wraps',
  [('''        for &[tag, pot, value] in triples {
            if tag > 47 {
''', '''        let mut at = 0_u16;
        while usize::from(at) < input.len() {
            let [tag, pot, value] = triples.get(usize::from(at) / 3).copied().unwrap_or_default();
            at = at.wrapping_add(3);
            if tag > 47 {
''')]),
 ('m10', '+', ['set:000001', 'dip:1'], 'c', 'destination calls itself for each hop, and passes the hops on without taking one off',
  [('''        let mut at = state[shuttle(i)];
        for _ in 0..state[shuttle(i) + 1] {
            at = state[pot(at)];
        }
        at
''', '''        fn hop(state: &State, at: u8, hops: u8) -> u8 {
            if hops == 0 { at } else { hop(state, state[pot(at)], hops) }
        }
        hop(state, state[shuttle(i)], state[shuttle(i) + 1])
''')]),
]

if __name__ == '__main__':
    wanted = sys.argv[1:] or ['1', '2', '3', '4']
    for hand in M:
        for name, kind, history, breaks, words, changes in M[hand]:
            if any(w in (str(hand), '%d/%s' % (hand, name)) for w in wanted):
                print('--- kind %s, breaks (%s): %s' % (kind, breaks, words))
                # Verus compiles no unsafe code that it doesn't know, unless it is told not to look. The code is the same.
                attribute = '#[verifier::assume_unsupported_attributes]\nunsafe extern "C" fn ds_pull'
                trial(hand, name, changes, history, witness_changes=[(attribute, '#[verifier::external_body]\n'+attribute)] if (hand, name) == (3, 'm02') else None)
