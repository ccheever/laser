"""Three harmless versions of each hand-in: h1 other names, h2 other comments, h3 functions in another order."""
import re, subprocess, sys
from trial import trial, ELM, WORK


def rename(text, names):
    parts = re.split(r'(//[^\n]*|"[^"\n]*")', text)  # comments and "C" stay
    code = ' '.join(parts[::2])
    for new in names.values():
        assert not re.search(r'\b%s\b' % new, code), new
    parts[::2] = [re.sub(r'\b(%s)\b' % '|'.join(names), lambda m: names[m[1]], part) for part in parts[::2]]
    return ''.join(parts)


def items(text, indent=''):
    """The items of a file or module, each with the comments and attributes before it."""
    out, now = [], []
    for line in text.splitlines(True):
        now.append(line)
        bare = line.rstrip('\n')
        if bare == indent+'}' or re.match(re.escape(indent)+r'[^\s/].*;$', bare):
            out.append(''.join(now))
            now = []
    return out, ''.join(now)


def join(parts):
    return '\n'.join(part.strip('\n')+'\n' for part in parts)


NAMES = {
 1: dict(State='Printer', POT='WHERE', HOPS='STEPS', NEXT='LINK', TINT='DYE', shuttle_at='shuttle_place', pot_at='pot_place', walk='follow', set='assign',
         fields='decode', print='dye_strip', pull='print_all', dip='stroke', readable='bytes_at', writable='bytes_at_mut', total='sum', free='room', ink='source',
         strip='target', u='inverse', mixed='mix', descriptors='strips', descriptor='one', entry='before', shuttle='number', start='first', end='last', s='printer',
         p='packet', n='packet_size', q='out_at', cap='out_size', input='given', output='wanted', triples='records', state='cells', pot='at', tint='shade', value='extra'),
 2: dict(printer='machine', State='Cells', Descriptor='Entry', shuttle='shuttle_pair', pot='pot_pair', follow='walk', parts='decode', print='dye_strip', set='assign',
         pull='print_all', dip='stroke', total='sum', free='room', strip='target', source='origin', rest='left_over', mix='mixed', descriptors='entries', descriptor='entry',
         before='old', number='which', s='cells_at', p='packet', n='packet_size', q='out_at', cap='out_size', input='given', output='wanted', triples='records', state='cells',
         tint='shade', value='extra', hops='steps', dye='byte', out='place', at='here'),
 3: dict(dye='press', bits='binary', long='number_at', walk='follow', print='dye_strip', set='assign', pull='print_all', dip='stroke', printer='owned', readable='may_read',
         writable='may_write', borrow_state='state_at', borrow_input='input_at', borrow_output='output_at', total='sum', d='left_over', u='inverse', e='mixed', i='k1', j='k2',
         k='count', head='start', list='entries', rest='room', ink='shade_at', old='before', pot='here', hops='steps', left='todo', tail='behind', to='target',
         masked='and_below', masked_word='and_below_word', shifted_word='shift_word', joined_word='or_word', s='cells', p='packet', n='packet_size', q='out_at', cap='out_size'),
 4: dict(printer='machine', State='Cells', shuttle='shuttle_place', pot='pot_place', destination='goes_to', fields='decode', print='dye_strip', set='assign', pull='print_all',
         dip='stroke', total='sum', strip='source', printed='target', one='unit', descriptors='entries', descriptor='entry', old='before', left='todo', s='cells_at',
         p='packet', n='packet_size', q='out_at', cap='out_size', input='given', output='wanted', triples='records', state='cells', tint='shade', value='extra', later='behind',
         count='number', table='list', pool='bytes', i='which'),
}


def comments(text, hand, nested=True):
    """Drops the comments that are there, and puts others in."""
    kept = []
    for line in text.splitlines(True):
        if re.match(r'\s*//', line):
            continue
        kept.append(re.sub(r'\s+// .*', '', line))
    text = ''.join(kept)
    n = [0]
    said = ["// TODO(ch): don't touch this without a new measurement.",
            '/* Was: while pot != next { pot = next; }  It didn\'t end for a "cycle" of two pots. */',
            '// The caller\'s side is unsafe, { this one } isn\'t. See unwrap() in the old version.',
            '/// Called by the C side, e.g. `ds_dip(s, 0xFFFF)`. Must not panic!() or loop {} for ever.',
            '/* Notes /* nested, as Rust allows */ about fn ds_set, unsafe { } and } brackets. */']
    if not nested:
        said[4] = '/* Notes about ds_set: unsafe { } and } brackets, "as before". */'
    out = []
    for line in text.splitlines(True):
        if re.match(r'\s*(pub )?(unsafe extern "C" )?fn \w+|\s*(let mut|return|for|while) ', line) and not re.search(r'broadcast|spec', line):
            c = said[n[0] % 5]
            before = ''.join(out[-3:])
            attribute = re.match(r'\s*(pub )?(unsafe extern "C" )?fn', line)
            if c.startswith('///') and (not attribute or re.search(r'#\[', before)):
                c = c[1:]
            out.append(re.match(r'\s*', line)[0]+c+'\n')
            n[0] += 1
        out.append(line)
    return ''.join(out)


def order(text, hand):
    if hand == 1:
        parts, rest = items(text)
        assert not rest.strip()
        head = [p for p in parts if '#![no_std]' in p]
        functions = [p for p in parts if re.search(r'^(pub )?(unsafe )?(extern "C" )?fn |^pub unsafe extern|^unsafe fn', p, re.M)]
        others = [p for p in parts if p not in head and p not in functions]
        functions = [p.replace(p[:p.index('/// The `n` bytes')], '') if '// ---- C boundary' in p else p for p in functions]
        return join(head+functions[::-1]+others)
    if hand in (2, 4):
        start = text.index('mod printer {')
        doc = text.rindex('\n\n', 0, start)+2 if hand == 4 else start
        end = text.index('\n}\n', start)+3
        inner, rest = items(text[text.index('\n', start)+1:end-2], '    ')
        assert not rest.strip()
        fixed = [p for p in inner if ' fn ' not in p]
        functions = [p for p in inner if ' fn ' in p]
        module = text[doc:text.index('\n', start)+1]+join(fixed[:1]+functions[::-1]+fixed[1:])+'}\n'
        exports, rest = items(text[end:])
        assert len(exports) == 3 and not rest.strip()
        return text[:doc].rstrip('\n')+'\n\n'+join(exports[::-1])+'\n'+module
    head = text[:text.index('verus! {')+len('verus! {')]+'\n\n'
    body = text[len(head)-1:text.rindex('} // verus!')]
    parts, rest = items(body)
    assert not rest.strip(), rest
    def inside(module):
        a = module.index('{\n', module.index('mod '))+2
        b = module.rindex('}')
        inner, rest = items(module[a:b], '    ')
        assert not rest.strip()
        fixed = [p for p in inner if not re.search(r'\bfn \w', p)]
        functions = [p for p in inner if re.search(r'\bfn \w', p)]
        return module[:a]+join([p for p in fixed if 'group' not in p]+functions[::-1]+[p for p in fixed if 'group' in p])+module[b:]
    parts = [inside(p) if re.search(r'^mod ', p, re.M) else p for p in parts]
    return head+join(parts[::-1])+'\n} // verus!\n'


def version(hand, which):
    text = (ELM/str(hand)/'shuttle.rs').read_text()
    if which == 'h1':
        return rename(text, NAMES[hand])
    return comments(text, hand, which == 'h2') if which in ('h2', 'h2b') else order(text, hand)


if __name__ == '__main__':
    wanted = sys.argv[1:] or ['1', '2', '3', '4']
    for hand in (1, 2, 3, 4):
        for which, words in (('h1', 'other names'), ('h2', 'other comments, one of them nested'), ('h2b', 'other comments'), ('h3', 'functions in another order')):
            if any(w in (str(hand), '%d/%s' % (hand, which)) for w in wanted):
                text = version(hand, which)
                print('--- harmless: '+words)
                r = trial(hand, which, None, ['set:000101_1102FE_120105', 'pull:3:0100_00_00000000_02000000_0103', 'dip:1'], whole=text)
                if r['build'] == 'release':
                    t = subprocess.run([sys.executable, str(ELM/'2/test.py'), str(WORK/str(hand)/'witness'/which/'shuttle.dylib'), '4', '7'], text=True, capture_output=True)
                    print('    model test: '+(t.stdout+t.stderr).strip().splitlines()[0])
