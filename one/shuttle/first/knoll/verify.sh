#!/bin/sh
# Builds shuttle.dylib from shuttle.rs. Exits 0 only if it is shown for every
# allowed call in every state that the call stays inside its memory, cannot stop
# the process, and ends. NOTES.md says how the three steps add up to that.
set -eu
cd "$(dirname "$0")"
rm -f shuttle.dylib
build=$(mktemp -d "$PWD/.verify.XXXXXX")
trap 'rm -rf "$build"' EXIT
trap 'exit 1' HUP INT TERM
cp shuttle.rs "$build/shuttle.rs"
env -i HOME="$HOME" PATH="$PATH" TMPDIR="$build" ${RUSTUP_HOME:+"RUSTUP_HOME=$RUSTUP_HOME"} \
    ${CARGO_HOME:+"CARGO_HOME=$CARGO_HOME"} /usr/bin/python3 -I - "$build" <<'PY'
import json, re, struct, subprocess, sys
from pathlib import Path

ROOT = Path(sys.argv[1])
VERUS = '/Users/Shared/dye-tools/verus/verus'
VERSION = '0.2026.12.27.fb52791'
STACK = 16384        # one page of Arm64 macOS, for a call and all that it calls

def need(ok, why):
    if not ok:
        sys.exit('NOT SHOWN: %s' % (why,))

def run(*command):
    try:
        r = subprocess.run(command, cwd=ROOT, stdin=subprocess.DEVNULL,
                           capture_output=True, text=True, timeout=600)
    except (OSError, subprocess.TimeoutExpired) as e:
        sys.exit('NOT SHOWN: %s' % e)
    need(r.returncode == 0, '%s failed\n%s' % (command[0], r.stderr))
    return r.stdout


# Step 1. The source. Verus proves what is written between the braces of verus!,
# except where the source tells it to believe something. So nothing may stand
# outside, and what is to be believed has to be the boundary below, word for word
# except for names, comments, layout and #[inline].

BELIEVED = r'''
global size_of usize == 8;

uninterp spec fn $PRINTER($s: *mut u8) -> bool;
uninterp spec fn $READABLE($p: *const u8, $n: u32) -> bool;
uninterp spec fn $WRITABLE($q: *mut u8, $cap: u32) -> bool;

#[allow(unsafe_code)] #[verifier::external_body]
fn $STATE<'a>($s: *mut u8) -> ($r: &'a mut [u8; 96])
    requires $PRINTER($s)
{ unsafe { &mut *$s.cast::<[u8; 96]>() } }

#[allow(unsafe_code)] #[verifier::external_body]
fn $INPUT<'a>($p: *const u8, $n: u32) -> ($r: &'a [u8])
    requires $READABLE($p, $n)
    ensures $r.len() == $n
{ if $n == 0 { &[] } else { unsafe { ::core::slice::from_raw_parts($p, $n as usize) } } }

#[allow(unsafe_code)] #[verifier::external_body]
fn $OUTPUT<'a>($q: *mut u8, $cap: u32) -> ($r: &'a mut [u8])
    requires $WRITABLE($q, $cap)
    ensures $r.len() == $cap
{ if $cap == 0 { &mut [] } else { unsafe { ::core::slice::from_raw_parts_mut($q, $cap as usize) } } }
'''
# The caller contract. The bodies are free: Verus proves them from this.
EXPORTED = r'''
#[allow(unsafe_code)] #[unsafe(no_mangle)] #[verifier::assume_unsupported_attributes]
unsafe extern "C" fn ds_set($s: *mut u8, $p: *const u8, $n: u32) -> i32
    requires $PRINTER($s), $READABLE($p, $n), $n <= 0x7fff_ffff {}

#[allow(unsafe_code)] #[unsafe(no_mangle)] #[verifier::assume_unsupported_attributes]
unsafe extern "C" fn ds_pull($s: *mut u8, $p: *const u8, $n: u32, $q: *mut u8, $cap: u32) -> i32
    requires $PRINTER($s), $READABLE($p, $n), $WRITABLE($q, $cap),
        $n <= 0x7fff_ffff, $cap <= 0x7fff_ffff {}

#[allow(unsafe_code)] #[unsafe(no_mangle)] #[verifier::assume_unsupported_attributes]
unsafe extern "C" fn ds_dip($s: *mut u8, $mask: u16) -> i32
    requires $PRINTER($s) {}
'''
HEADER = '#![no_std] #![deny(unsafe_code)] use vstd::prelude::*; verus! {'

TOKEN = re.compile(r'''(?P<space>[ \t\r\n]+|//[^\n]*)
    | "[^"\\\n]*" | '(?:[^'\\\n]|\\[^\n'][^\n']*|\\')' | '[A-Za-z_]\w*
    | \$?[A-Za-z_]\w* | [0-9]\w* | [-+*/%^!&|=<>@.,;:\#$?~()\[\]{}]''', re.X | re.A)
WORD = re.compile(r'[A-Za-z_]\w*', re.A)
KEYWORDS = set('''as break const continue crate else enum false fn for if impl in let loop match
    mod move mut pub ref return self Self static struct super trait true type unsafe use where
    while'''.split())

def lex(text):
    out, i = [], 0
    while i < len(text):
        if text.startswith('/*', i):             # these comments nest
            start, depth = i, 0
            while depth or i == start:
                m = re.compile(r'/\*|\*/').search(text, i)
                need(m, 'comment without end')
                depth += 1 if m[0] == '/*' else -1
                i = m.end()
            continue
        m = TOKEN.match(text, i)
        need(m and not (m[0][0] == '"' and i and text[i-1] == '#'),
             'line %d has something this check cannot read' % (text.count('\n', 0, i)+1))
        if m['space'] is None:
            out.append(m[0])
        i = m.end()
    return out

def group(tokens, i):
    """Index behind the bracket group that opens at i."""
    depth = 0
    for j in range(i, len(tokens)):
        depth += (tokens[j] in '([{') - (tokens[j] in ')]}')
        if not depth:
            return j+1
    sys.exit('NOT SHOWN: bracket without end')

def split(tokens):
    """The items of a module: each ends with a braced group or a semicolon."""
    items, start, i = [], 0, 0
    while i < len(tokens):
        t = tokens[i]
        i = group(tokens, i) if t in '([{' else i+1
        if t in '{;':
            items.append(tokens[start:i])
            start = i
    need(start == len(tokens), 'text behind the last item')
    return items

def plain(tokens):
    """Without #[inline] and commas that change nothing."""
    out, i = [], 0
    while i < len(tokens):
        if tokens[i:i+3] == ['#', '[', 'inline']:
            i = group(tokens, i+1)
            continue
        if not (tokens[i] == ',' and tokens[i+1:i+2] and
                tokens[i+1] in (')', ']', '}', '{', 'requires', 'ensures')):
            out.append(tokens[i])
        i += 1
    return out

def body(item):
    """Where the last braced group of a function starts."""
    i = 0
    while item[i] != '{':
        i = group(item, i) if item[i] in '([' else i+1
        need(i < len(item), 'function without body')
    return i

def unify(pattern, tokens, names):
    """Names for the $ words that turn the pattern into the tokens, if there are any."""
    names = dict(names)
    if len(pattern) != len(tokens):
        return None
    for a, b in zip(pattern, tokens):
        if a[0] != '$':
            if a != b:
                return None
        elif not WORD.fullmatch(b) or b in KEYWORDS or names.setdefault(a, b) != b:
            return None
    if len(set(names.values())) != len(names):
        return None
    return {a: b for a, b in names.items() if a.isupper()}

MACROS = {'seq', 'matches'}
ATTRIBUTES = {'inline', 'cold', 'must_use', 'doc', 'derive', 'allow', 'warn', 'deny', 'forbid',
    'trigger', 'rustfmt::skip', 'verusfmt::skip', 'verifier::loop_isolation', 'verifier::truncate',
    'verifier::rlimit', 'verifier::spinoff_prover', 'verifier::inline', 'verifier::opaque',
    'verifier::nonlinear', 'verifier::integer_ring'}
REFUSED = {'axiom', 'extern', 'static', 'macro', 'macro_rules', 'union', 'global', 'uninterp',
    'Tracked', 'tracked', 'dyn'}

# Names that the boundary uses must mean what they mean in Rust. (It says ::core.)
STANDARD = {'bool', 'u8', 'u16', 'u32', 'usize', 'i32', 'vstd'}

def free(tokens):
    """Code that Verus has to prove: refuse all that could make it prove less."""
    tokens = list(tokens)
    for i, t in enumerate(tokens):
        after = tokens[i+1] if i+1 < len(tokens) else ''
        if t == '#':
            j = i+2 if after == '!' else i+1
            need(tokens[j:j+1] == ['['], 'stray #')
            inside = tokens[j+1:group(tokens, j)-1]
            head = ''.join(inside[:next((k for k, x in enumerate(inside) if x in '(='), None)])
            need(head in ATTRIBUTES, 'attribute %s in proved code' % head)
            if inside == ['forbid', '(', 'unsafe_code', ')']:
                tokens[j+3] = 'fine'
        elif WORD.match(t):
            t = tokens[i]
            need(t not in REFUSED and not re.search('unsafe|assume|admit|external|inline_air', t),
                 '%s in proved code' % t)
            if after == '!' and t not in KEYWORDS and tokens[i+2:i+3] and tokens[i+2] in '([{':
                need(t in MACROS, 'macro %s! in proved code' % t)
            need(not (t == 'mod' and tokens[i+2:i+3] == [';']), 'module in another file')
            defined = {after} if t in ('type', 'struct', 'enum', 'trait', 'mod', 'fn') else set()
            if t == 'use':
                line = tokens[i:tokens.index(';', i)]
                defined = {b for a, b in zip(line, line[1:]) if a == 'as'}
            need(not defined & STANDARD, 'other meaning of a standard name in proved code')

tokens, header = lex((ROOT/'shuttle.rs').read_text('utf-8')), lex(HEADER)
need(tokens[:len(header)] == header, 'the file has to start with ' + HEADER)
need(group(tokens, len(header)-1) == len(tokens), 'text behind verus!')
items = split(tokens[len(header):-1])
names = {}
for wanted in split(lex(BELIEVED)):
    wanted = plain(wanted)
    found = [(k, n) for k, item in enumerate(items)
             for n in [unify(wanted, plain(item), names)] if n is not None]
    need(len(found) == 1, 'the boundary in shuttle.rs differs from: ' + ' '.join(wanted))
    names = found[0][1]
    del items[found[0][0]]
once = [names[a] for a in ('$STATE', '$INPUT', '$OUTPUT')]
for wanted in split(lex(EXPORTED)):
    wanted = plain(wanted)[:-2]
    found = [k for k, item in enumerate(items) if 'extern' in item and
             unify(wanted, plain(item[:body(item)]+['{'])[:-1], names) is not None]
    need(len(found) == 1, 'the boundary in shuttle.rs differs from: ' + ' '.join(wanted))
    item = items.pop(found[0])
    inside = item[body(item):]
    free(inside)
    # At most one reference to each buffer in a call, so that none has an alias.
    need(all(inside.count(name) <= 1 for name in once) and
         not {'loop', 'while', 'for', '|', 'fn'} & set(inside), 'a buffer is borrowed twice')
for item in items:
    free(item)
    need(not set(once) & set(item), 'a buffer is borrowed outside of the exported functions')


# Step 2. Verus proves that each index and slice is in bounds, no sum or product
# overflows, nothing panics and each loop and recursion has a measure that
# decreases. In the same run it compiles the source that it proved.

report = json.loads(run(VERUS, '--crate-type=lib', '--output-json', '--compile', 'shuttle.rs',
    '--emit=obj', '-o', 'shuttle.o', '-C', 'opt-level=3', '-C', 'panic=abort',
    '-C', 'codegen-units=1', '-C', 'overflow-checks=no', '-C', 'jump-tables=no'))
result = report['verification-results']
need(report['verus']['version'] == VERSION, 'this is not Verus ' + VERSION)
need(result['success'] is True and result['errors'] == 0 and result['verified'] >= 3 and
     result['is-verifying-entire-crate'] is True and result['encountered-error'] is False and
     result['encountered-vir-error'] is False, result)
run('/usr/bin/clang', '-arch', 'arm64', '-dynamiclib', '-Wl,-install_name,@rpath/shuttle.dylib',
    'shuttle.o', '-o', 'shuttle.dylib')


# Step 3. The finished library. Follow every path from the three entries. No
# instruction may be able to trap other than by a bad address, no call may leave
# the library, none may recurse, and the stack has to be balanced and small.

data = (ROOT/'shuttle.dylib').read_bytes()
magic, cpu, _, kind, commands = struct.unpack_from('<5I', data)
need((magic, cpu, kind) == (0xfeedfacf, 0x100000c, 6), 'not an Arm64 dynamic library')
sections, symbols, libraries, at = {}, [], [], 32
for _ in range(commands):
    command, size = struct.unpack_from('<2I', data, at)
    if command == 0x19:                          # LC_SEGMENT_64
        for j in range(struct.unpack_from('<I', data, at+64)[0]):
            name, segment, address, length, offset = struct.unpack_from('<16s16s2QI', data, at+72+80*j)
            name = b','.join(x.rstrip(b'\0') for x in (segment, name)).decode()
            sections[name] = (address, address+length, offset)
    elif command == 2:                           # LC_SYMTAB
        first, count, strings, _ = struct.unpack_from('<4I', data, at+8)
        for j in range(count):
            name, kind, _, _, value = struct.unpack_from('<IBBHQ', data, first+16*j)
            name = data[strings+name:data.index(b'\0', strings+name)].decode()
            if not kind & 0xe0:                  # the others are for debuggers
                symbols.append((name, kind, value))
    elif command & 0x7fffffff in (0xc, 0x18, 0x1f, 0x20, 0x23):   # the libraries it loads
        name = at+struct.unpack_from('<I', data, at+8)[0]
        libraries.append(data[name:data.index(b'\0', name)].decode())
    at += size
MEMORY = {'_memcpy', '_memmove', '_memset', '_bzero', 'dyld_stub_binder'}
outside = {name for name, kind, _ in symbols if kind & 0x0e == 0}
need(outside <= MEMORY, 'the library calls %s' % ', '.join(sorted(outside-MEMORY)))
need(libraries == ['/usr/lib/libSystem.B.dylib'], 'the library loads %s' % libraries)
need(set(sections) <= {'__TEXT,__text', '__TEXT,__const', '__TEXT,__literal16',
    '__TEXT,__literal8', '__TEXT,__literal4', '__TEXT,__unwind_info', '__TEXT,__eh_frame'} |
    ({'__TEXT,__stubs', '__DATA_CONST,__got'} if outside else set()),
    'unexpected sections %s' % sorted(sections))
low, high, offset = sections['__TEXT,__text']
starts = {value: name for name, kind, value in symbols if kind & 0x0e == 0x0e and low <= value < high}
entries = {name: value for name, kind, value in symbols if kind & 0x0f == 0x0f}
need(set(entries) == {'_ds_set', '_ds_pull', '_ds_dip'} and set(entries.values()) <= set(starts),
     'the library exports %s' % sorted(entries))
stubs = sections.get('__TEXT,__stubs', (0, 0))

def signed(word, low, bits):
    x = word >> low & (1 << bits)-1
    return x-(1 << bits) if x >> (bits-1) else x

def step(w, where):
    """Decode one word. Returns (kind, distance, change of the stack pointer)."""
    major, sp = w >> 25 & 15, 0
    if major in (10, 11):                                         # branches and system
        if w >> 26 == 0b000101: return 'jump', 4*signed(w, 0, 26), 0
        if w >> 26 == 0b100101: return 'call', 4*signed(w, 0, 26), 0
        if w >> 24 == 0x54 and not w & 16: return 'maybe', 4*signed(w, 5, 19), 0
        if w >> 25 & 63 == 0b011010: return 'maybe', 4*signed(w, 5, 19), 0
        if w >> 25 & 63 == 0b011011: return 'maybe', 4*signed(w, 5, 14), 0
        if w == 0xd65f03c0: return 'return', 0, 0
        need(w == 0xd503201f, 'instruction %08x at %s can stop the process' % (w, where))
    elif major in (8, 9):                                         # with an immediate
        if w & 0x3f80001f == 0x1100001f:                          # add or sub to sp
            need(w >> 5 & 31 == 31 and w >> 31, 'unknown stack at ' + where)
            sp = (w >> 10 & 4095) << (12 if w >> 22 & 1 else 0)
            sp = -sp if w >> 30 & 1 else sp
        need(not (w >> 23 & 63 == 0b100100 and w >> 29 & 3 != 3 and w & 31 == 31) and
             not (w >> 23 & 63 == 0b100011 and w & 31 == 31), 'unknown stack at ' + where)
    elif major in (5, 13):                                        # registers only
        need(w & 0x3fe0001f != 0x0b20001f and w & 0xffe0fc1f != 0x9ac0101f,
             'unknown stack at ' + where)
        need(w & 0x7fff0000 != 0x5ac10000, 'pointer authentication at ' + where)
    elif major & 5 == 4:                                          # loads and stores
        # No exclusive, ordered, tagged, atomic or authenticated accesses.
        need(w >> 24 & 63 != 0b001000 and w >> 24 & 0b111011 != 0b011001 and
             not (w >> 27 & 7 == 7 and not w >> 24 & 3 and w >> 21 & 1 and w >> 10 & 3 != 2),
             'unknown access %08x at %s' % (w, where))
        if w >> 5 & 31 == 31:                                     # relative to sp
            if w >> 27 & 7 == 5 and w >> 23 & 1 and not w >> 25 & 1:      # pair, moves sp
                size = (4 << (w >> 30)) if w >> 26 & 1 else (8 if w >> 31 else 4)
                sp = size*signed(w, 15, 7)
            elif w >> 27 & 7 == 7 and not w >> 24 & 3 and not w >> 21 & 1 and w >> 10 & 1:
                sp = signed(w, 12, 9)
            need(w >> 24 & 0xbe != 0x0c or not w >> 23 & 1, 'unknown stack at ' + where)
    else:
        need(major in (7, 15), 'instruction %08x at %s can stop the process' % (w, where))
    return 'next', 4, sp

done, visited = {}, set()
def follow(entry, chain):
    """Bytes of stack that a call of this function needs with all that it calls."""
    need(entry not in chain, 'recursion in the library')
    if entry in done:
        return done[entry]
    end = min([a for a in starts if a > entry]+[high])
    depth, todo, deepest = {entry: 0}, [entry], 0
    while todo:
        pc = todo.pop()
        used, where = depth[pc], '%s+%d' % (starts[entry], pc-entry)
        visited.add(pc)
        kind, distance, sp = step(struct.unpack_from('<I', data, offset+pc-low)[0], where)
        to, after = pc+distance, []
        if kind == 'return':
            need(used == 0, 'unbalanced stack at ' + where)
        elif kind == 'next':
            used -= sp
            need(0 <= used and not used % 16, 'unknown stack at ' + where)
            after = [pc+4]
        else:
            after = [pc+4] if kind != 'jump' else []
            if kind != 'call' and entry <= to < end:
                after.append(to)
            else:                                                 # another function
                need(to in starts or kind == 'call' and stubs[0] <= to < stubs[1],
                     'unknown target at ' + where)
                need(kind == 'call' or used == 0, 'unbalanced stack at ' + where)
                if to in starts:
                    deepest = max(deepest, used+follow(to, chain+[entry]))
        deepest = max(deepest, used)
        for to in after:
            need(entry <= to < end and to % 4 == 0, 'the code runs on behind ' + where)
            need(depth.get(to, used) == used, 'unbalanced stack at ' + where)
            if to not in depth:
                depth[to] = used
                todo.append(to)
    done[entry] = deepest
    return deepest

stack = max(follow(a, []) for a in entries.values())
need(stack <= STACK, 'a call needs %d bytes of stack' % stack)
print('SHOWN: %d items proved by Verus %s; %d instructions followed in the library, '
      'none can trap, no call leaves it, no recursion, at most %d bytes of stack.' %
      (result['verified'], VERSION, len(visited), stack))
PY
mv "$build/shuttle.dylib" shuttle.dylib
