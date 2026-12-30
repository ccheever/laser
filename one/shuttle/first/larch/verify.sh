#!/bin/sh
# Builds shuttle.dylib from shuttle.rs, and installs it here only if tools
# show that every call stays within its memory, never traps and always returns.
# NOTES.md has the argument. Needs rustc 1.100.1, Kani 0.68.0, Xcode's clang,
# nm and otool, and the Python 3 of macOS.
set -eu
cd "$(dirname "$0")"
export LC_ALL=C
unset RUSTC_BOOTSTRAP RUSTFLAGS
work=$(mktemp -d "$PWD/.verify.XXXXXX")
trap 'rm -rf "$work"' EXIT
trap 'exit 1' HUP INT TERM

rust() {
    RUSTUP_TOOLCHAIN=1.100.1 rustc --edition=2024 --crate-type=lib --crate-name=shuttle \
        -C panic=abort -C overflow-checks=yes -C debug-assertions=no "$@"
}
RUSTUP_TOOLCHAIN=1.100.1 rustc --version | grep '^rustc 1\.100\.1 '
kani --version | grep '^Kani Rust Verifier 0\.68\.0 '

# The library, with the build command of NOTES.md. No library but the system's
# is linked, and that one has no function that a panic in Rust needs.
rust --emit=obj -C opt-level=3 -C codegen-units=1 -C jump-tables=no -o "$work/shuttle.o" shuttle.rs
clang -dynamiclib -Wl,-install_name,@rpath/shuttle.dylib -Wl,-exported_symbol,_ds_set \
    -Wl,-exported_symbol,_ds_pull -Wl,-exported_symbol,_ds_dip "$work/shuttle.o" -o "$work/shuttle.dylib"
nm -m "$work/shuttle.dylib" > "$work/symbols"
otool -l "$work/shuttle.dylib" > "$work/commands"
otool -tvj "$work/shuttle.dylib" > "$work/text"

# The algorithm alone: blanks out the items that have the word unsafe, and
# compiles the others with unsafe code forbidden.
mkdir "$work/safe" "$work/kani"
/usr/bin/python3 -I - "$work/safe/shuttle.rs" <<'PY'
import re
import sys

TOKEN = re.compile(r"""//[^\n]*|/\*.*?\*/|r(\#*)".*?"\1|"(?:\\.|[^"\\])*"|'(?:\\[^']+|[^'\\])'|\w+|.""", re.S)
kept, item, words, depth, program = '', '', [], 0, []
for token in TOKEN.finditer(open('shuttle.rs').read()):
    token = token[0]
    item += token
    if not re.match(r'//|/\*|\s', token):
        words.append(token)
    depth += (token in ('{', '(', '[')) - (token in ('}', ')', ']'))
    # An item ends here, or an attribute of the whole file.
    if depth == 0 and (token in ('}', ';') or token == ']' and words[:2] == ['#', '!']):
        kept += re.sub(r'[^\n]', ' ', item) if 'unsafe' in words else item
        program += words
        item, words = '', []
open(sys.argv[1], 'w').write(kept + item)
program = ' '.join(program + words)
# All builds here must see the same program, for any Arm64 Mac.
if re.search(r'\b(?:cfg\w* [(!]|(?:env|option_env|include\w*) !|target_feature\b)', program):
    sys.exit('unproved: the program may differ from build to build')
# Core calls back what implements its traits. Closures and what derive writes
# are fine, for other code this says too little about the calls.
for item in re.findall(r'\bimpl\b([^{;]*) for (?!<)', program):
    for _ in range(9):
        item = re.sub(r'<[^<>]*>', '', item)
    if not re.search(r'\btrait ' + re.escape((item.split() or ['?'])[-1]) + r'\b', program):
        sys.exit('unproved: implements a trait of another crate:' + item)
PY
(cd "$work/safe" && rust --emit=mir -C opt-level=0 -F unsafe_code -A dead_code -o ../safe.mir shuttle.rs)
rust --emit=mir -C opt-level=0 -o "$work/whole.mir" shuttle.rs

/usr/bin/python3 -I - "$work" <<'PY'
from bisect import bisect_right
from graphlib import CycleError, TopologicalSorter
import re
import sys
from pathlib import Path

work = Path(sys.argv[1])


def require(ok, *why):
    if not ok:
        sys.exit('unproved: ' + ' '.join(map(str, why)))


def acyclic(graph, what):
    """The nodes, callees first."""
    try:
        return list(TopologicalSorter(graph).static_order())
    except CycleError as error:
        require(False, what, 'is recursive:', *error.args[1])


# Part 1. The MIR of the compiler: the program with each call, loop, operator,
# macro and destructor spelled out.

def functions(file):
    text = re.sub(r'\bstd::', 'core::', (work/file).read_text())
    found = {}
    for head, body in re.findall(r'^fn (.*) \{\n((?:.*\n)*?)\}$', text, re.M):
        name = head[:head.index('(')]
        require(found.get(name, (head, body)) == (head, body), 'two functions', name)
        found[name] = head, body
    heads = set(re.findall(r'^(?:\w+ )*fn (.*) \{$', text, re.M))
    require(heads == {head for head, _ in found.values()}, 'unread function in', file)
    return found


whole, safe = functions('whole.mir'), functions('safe.mir')
require(safe and all(whole.get(name) == safe[name] for name in safe),
        'the algorithm means something else without the boundary')

# Iterators of core that end, and those that end if the first of their type
# arguments do. The program has no iterators of its own.
SOURCES = {'Range', 'RangeInclusive', 'Iter', 'IterMut', 'IntoIter', 'Windows', 'ArrayWindows', 'Chunks',
           'ChunksMut', 'ChunksExact', 'ChunksExactMut', 'RChunks', 'RChunksMut', 'RChunksExact',
           'RChunksExactMut'}
ADAPTORS = {'Zip': 2, 'Chain': 2, 'Enumerate': 1, 'Rev': 1, 'Take': 1, 'Skip': 1, 'StepBy': 1, 'Copied': 1,
            'Cloned': 1, 'Map': 1, 'Filter': 1, 'FilterMap': 1, 'TakeWhile': 1, 'SkipWhile': 1, 'MapWhile': 1,
            'Inspect': 1, 'Peekable': 1, 'Fuse': 1}
# Functions of core that end if the closures passed to them do. Whether they
# can panic does not matter here but in part 2.
CORE = re.compile('|'.join((
    r'core::num::<impl [ui](?:8|16|32|64|128|size)>::\w+', r'(?:core::)?(?:slice|array)::<impl \[.*\]>::\w+',
    r'(?:core::option::)?Option::<.*>::\w+', r'(?:core::result::)?Result::<.*>::\w+',
    r'(?:core::slice::)?R?Chunks\w*::<.*>::\w+', r'core::ops::Range\w*::<.*>::\w+',
    r'core::(?:mem::(?:swap|replace|take)|cmp::(?:min|max)|array::from_fn)', r'<.* as IntoIterator>::into_iter',
    r'<.* as (?:core::\w+::)?(?:Clone|Default|PartialEq|Eq|PartialOrd|Ord|From|Into|TryFrom|TryInto|Index|'
    r'IndexMut|Try|FromResidual|(?:Neg|Not|Add|Sub|Mul|Div|Rem|BitAnd|BitOr|BitXor|Shl|Shr)(?:Assign)?)'
    r'(?:<.*>)?>::\w+',
    r'<\{closure@.*\} as Fn(?:Mut|Once)?<.*>>::call\w*', r'(?:core::)?(?:fmt::)?(?:rt::)?Arguments?::<.*>::\w+')))
PANIC = re.compile(r'(?:core::panicking::)?(?:panic|assert_failed)\w*')


def split(text):
    """Splits at the commas outside of brackets."""
    parts, depth = [''], 0
    for c in text.replace('->', '  '):
        depth += (c in '<([{') - (c in '>)]}')
        if c == ',' and depth == 0:
            parts.append('')
        else:
            parts[-1] += c
    return [part.strip() for part in parts]


def finite(kind):
    """Does an iterator of this type end?"""
    name, _, rest = re.sub(r'^&mut ', '', kind).partition('<')
    name = re.sub(r'^core::(?:\w+::)+', '', name)
    return name in SOURCES or name in ADAPTORS and all(map(finite, split(rest[:-1])[:ADAPTORS[name]]))


def callee(call):
    """FUNCTION of `FUNCTION(ARGUMENTS)`, and FUNCTION without type arguments."""
    depth = 0
    for i in range(len(call)-1, -1, -1):
        depth += (call[i] == ')') - (call[i] == '(')
        if depth == 0:
            return call[:i], re.sub(r'::<(?:[^<>]|<(?:[^<>]|<[^<>]*>)*>)*>$', '', call[:i])
    require(False, 'unread call', call)


def enters(function, plain):
    """The functions of the program that a call may enter."""
    if plain in whole:
        return {plain}
    iterator = re.fullmatch(r'<(.*) as (?:Iterator|DoubleEndedIterator|ExactSizeIterator)>::\w+', plain)
    if iterator:
        require(finite(iterator[1]), 'not known to end:', function)
        return set()
    trait = re.fullmatch(r'<.* as ([\w:]+)(?:<.*>)?>::(\w+)', plain)
    own = {name for name in whole if name.startswith('<impl at ') and '::' in plain
           and name.split('>::', 1)[1] == plain.rsplit('::', 1)[1]
           or trait and name == trait[1] + '::' + trait[2]}
    require((own or CORE.fullmatch(plain)) and 'unchecked' not in plain, 'call of', function)
    return own


JUMP = re.compile(r'(?:(_\d+) = )?(.*) -> (?:\[(.*)\]|(bb\d+)|unwind \w+(?:\(\w+\))?);')


def flow(blocks):
    """Where the last line of each block leads, and which one is a call."""
    cases, calls = {}, {}
    for block, code in blocks.items():
        cases[block] = []
        if code[-1] in ('return;', 'unreachable;'):
            continue
        jump = JUMP.fullmatch(code[-1])
        require(jump, 'unread end of a block:', code[-1])
        result, what, several, one = jump.groups()
        for case in split(several) if several else ['goto: ' + one] if one else []:
            if not re.fullmatch(r'unwind (?:unreachable|terminate\(\w+\))', case):
                label, target = case.split(': ')
                cases[block].append((label, target))
        if result:
            calls[block] = callee(what)
        else:
            require(re.fullmatch(r'goto|switchInt\(.*\)|assert\(.*\)', what), 'unread end:', code[-1])
    return cases, calls


NEXT = re.compile(r'(_\d+) = <(.*) as (?:Iterator>::next|DoubleEndedIterator>::next_back)'
                  r'\((?:copy|move) (_\d+)\) -> \[return: (bb\d+), .*\];')


def spent(loop, blocks, cases):
    """Jumps in a loop that can be made only finitely often before it is left."""
    def lines(local):
        return [(b, line) for b in loop for line in blocks[b] if re.search(rf'(?<!\w){local}(?!\w)', line)]

    before = {b: [a for a in cases for _, target in cases[a] if target == b] for b in cases}
    for b in loop:
        code = blocks[b]
        # The way for Some after a step of an iterator that ends, if the loop
        # does nothing with the iterator but such steps.
        step = NEXT.fullmatch(code[-1])
        made = step and finite(step[2]) and re.fullmatch(rf'{step[3]} = &mut (_\d+);', '\n'.join(code[-2:-1]))
        if made and before[step[4]] == [b] and len(lines(step[3])) == 2 and all(
                line == blocks[c][-2] and re.fullmatch(rf'_\d+ = &mut {made[1]};', line)
                and NEXT.fullmatch(blocks[c][-1]) for c, line in lines(made[1])):
            test = '\n'.join(blocks[step[4]][-2:])
            way = dict(cases[step[4]])
            if re.fullmatch(rf'(_\d+) = discriminant\({step[1]}\);\nswitchInt\(move \1\) -> .*', test):
                some = way.get('1') or '0' in way and way['otherwise']
                if some and [target for _, target in cases[step[4]]].count(some) == 1:
                    yield step[4], some
        # Every way on after a step of a counter that the loop changes in no
        # other place. The step is checked, so the counter never wraps around.
        count = re.fullmatch(r'(_\d+) = move \((_\d+)\.0: [ui]\w+\);', code[0])
        if count and len(before[b]) == 1:
            add = re.fullmatch(rf'{count[2]} = (?:Add|Sub)WithOverflow\(copy {count[1]}, const [1-9]\d*_[ui]\w+\);\n'
                               rf'assert\(!move \({count[2]}\.1: bool\), .*', '\n'.join(blocks[before[b][0]][-2:]))
            if add and [line for _, line in lines(count[1]) if line.startswith(count[1] + ' = ')] == [code[0]] \
                    and not re.search(rf'&(?:mut|raw \w+) {count[1]}(?!\w)', str(blocks)):
                for _, target in cases[b]:
                    yield b, target


def loops(graph):
    reach = {}
    for b in graph:
        reach[b], todo = set(), list(graph[b])
        while todo:
            c = todo.pop()
            if c not in reach[b]:
                reach[b].add(c)
                todo.extend(graph[c])
    return {frozenset(c for c in reach[b] if b in reach[c]) for b in graph if b in reach[b]}


def ends(name, graph, blocks, cases):
    """Takes the jumps out of a loop that can be made only finitely often. The
    loops in what is left have to end by themselves, for the same reason."""
    number = 0
    for loop in loops(graph):
        left = {b: graph[b] & loop for b in loop}
        jumps = [(b, target) for b, target in spent(loop, blocks, cases) if target in left[b]]
        require(jumps, 'a loop in', name, 'is not known to end')
        for b, target in jumps:
            left[b] = left[b] - {target}
        number += 1 + ends(name, left, blocks, cases)
    return number


# All that a function outside of the safe part may do: pass values on, compare
# them, branch, and call functions of the program or one of these three. So it
# accesses nothing by itself, and part 3 looks at the two that make slices.
VALUE = r'(?:(?:copy|move) _\d+|const -?\w+)'
PLAIN = re.compile('|'.join((
    rf'_\d+ = {VALUE}(?: as .* \((?:IntToInt|PtrToPtr|PointerCoercion\(\w+, \w+\))\))?;',
    rf'_\d+ = (?:Eq|Ne|Lt|Le|Gt|Ge|Not)\({VALUE}(?:, {VALUE})?\);',
    r"_\d+ = const [\w:<>', ]+::promoted\[\d+\];")))
LEND = re.compile(r"core::slice::from_raw_parts(?:_mut)?::<'_, u8>|core::ptr::\w+::<impl \*(?:const|mut) u8>::is_null")

exports = {name.rsplit('::', 1)[-1]: name for name in whole if re.search(r'(?:^|::)ds_(?:set|pull|dip)$', name)}
require(len(exports) == 3, 'exports', *exports)
calls_of, flows, lends, total, todo = {}, {}, set(), 0, list(exports.values())
while todo:
    # Every function that a call from C can enter.
    name = todo.pop()
    if name in calls_of:
        continue
    head, body = whole[name]
    blocks = {label: [line.strip() for line in code.splitlines()] for label, code in
              re.findall(r'^    (bb\d+)(?: \(cleanup\))?: \{\n((?:.*\n)*?)    \}$', body, re.M)}
    require(blocks and len(blocks) == len(re.findall(r'^ +bb\d+.*: \{$', body, re.M)), 'unread', name)
    cases, calls = flows[name] = flow(blocks)
    calls_of[name] = {other for other in whole if other.startswith(name + '::{closure')}
    for block, (function, plain) in calls.items():
        if name not in safe and LEND.fullmatch(function):
            lends.add(name)
            continue
        require(name in safe or plain in whole, name, 'is not safe and calls', function)
        if cases[block] or not PANIC.fullmatch(plain):
            calls_of[name] |= enters(function, plain)
    for line in (line for code in blocks.values() for line in code[:-1] if name not in safe):
        again = re.fullmatch(r'_\d+ = &(?:mut )?\(\*(_\d+)\);', line)
        borrowed = again and re.search(rf'(?<!\w){again[1]}: &', head + body)
        require(PLAIN.fullmatch(line) or borrowed, name, 'is not safe and does', line)
    total += ends(name, {b: {target for _, target in cases[b]} for b in cases}, blocks, cases)
    todo += calls_of[name]

# Part 3 runs the boundary on empty slices. So nothing that the safe part
# returns may decide which slices the boundary makes: it makes them before.
returns = set(safe)
for name in acyclic(calls_of, 'the program'):
    lends |= {name} if calls_of[name] & lends else set()
    returns |= {name} if calls_of[name] & returns else set()
for name in set(calls_of) - set(safe):
    cases, calls = flows[name]
    for block in calls:
        if calls[block][1] in returns:
            after, todo = set(), [block]
            while todo:
                new = {target for _, target in cases[todo.pop()]} - after
                after |= new
                todo += new
            for function, plain in (calls[b] for b in after if b in calls):
                require(plain in whole and plain not in lends, name, 'calls', function, 'after the safe part')
require(exports['ds_dip'] not in lends, 'ds_dip makes a slice')
print('Program: %d functions, %d of them safe, no recursion, %d loops that end.'
      % (len(calls_of), len(set(calls_of) & set(safe)), total))

# Part 2. The linked library: every instruction that a call can reach.

EXPORTS = {'_ds_set', '_ds_pull', '_ds_dip'}
starts, exports = {}, []
for line in (work/'symbols').read_text().splitlines():
    symbol = re.fullmatch(r'([0-9a-f]{16}) \(__TEXT,__(text|const)\) (external|non-external)'
                          r'(?: \(was a private external\))? (\S+)', line)
    require(symbol, 'symbol', line)
    if symbol[2] == 'text':
        starts[int(symbol[1], 16)] = symbol[4]
    if symbol[3] == 'external':
        exports.append(symbol[4])
require(sorted(exports) == sorted(EXPORTS) and EXPORTS <= set(starts.values()), 'exports', *exports)

commands = (work/'commands').read_text()
sections = re.findall(r'^  sectname (\S+)\n   segname (\S+)\n      addr (\S+)\n      size (\S+)$', commands, re.M)
require(len(sections) == commands.count('sectname'), 'unread section')
for section, segment, _, _ in sections:
    require(segment == '__TEXT' and section in ('__text', '__const', '__literal4', '__literal8', '__literal16',
                                                '__unwind_info', '__eh_frame'), 'section', segment, section)
[(start, size)] = [(int(a, 16), int(b, 16)) for section, _, a, b in sections if section == '__text']
code = {}
for line in (work/'text').read_text().splitlines()[2:]:
    if not re.fullmatch(r'\S+:', line):
        address, word, instruction = line.split('\t', 2)
        code[int(address, 16)] = int(word, 16), ' '.join(instruction.split())
require(sorted(code) == list(range(start, start+size, 4)) and min(starts) == start, 'unread code')
order = sorted(starts)


def field(word, low, bits):
    """The signed offset of a branch, in bytes."""
    value = word >> low & (1 << bits) - 1
    return 4 * (value - (value >> bits-1 << bits))


calls_of, frame = {f: set() for f in starts}, dict.fromkeys(starts, 0)
seen, todo = set(), list(starts)
while todo:
    pc = todo.pop()
    if pc in seen:
        continue
    seen.add(pc)
    word, text = code[pc]
    inside = order[bisect_right(order, pc)-1]
    offset, runs_on = None, True
    require(re.match(r'[a-z]', text) and not text.startswith('udf'), 'instruction', text)
    # Bits 25 to 28 tell the group of an instruction.
    if word >> 26 & 7 == 5:
        # Branches, exceptions, system. Allowed are direct branches and calls,
        # nop and return.
        if word >> 26 & 31 == 5:
            offset, runs_on = field(word, 0, 26), word >> 31 == 1
        elif word >> 24 == 0x54 or word >> 25 & 63 == 26:
            offset = field(word, 5, 19)
        elif word >> 25 & 63 == 27:
            offset = field(word, 5, 14)
        else:
            require(word in (0xd503201f, 0xd65f03c0), 'instruction', text)
            runs_on = word == 0xd503201f
    else:
        # Arithmetic with immediates, loads and stores, arithmetic, vectors.
        require(word >> 26 & 7 == 4 or word >> 25 & 5 == 4 or word >> 25 & 7 in (5, 7), 'instruction', text)
    if offset is not None:
        target = pc + offset
        require(target in code, 'jump', text)
        if word >> 26 == 37 or order[bisect_right(order, target)-1] != inside:
            require(target in starts, 'jump', text)
            calls_of[inside].add(target)
        else:
            todo.append(target)
    if runs_on:
        require(pc+4 in code and pc+4 not in starts, 'code runs on after', text)
        todo.append(pc+4)
    # Stack: only fixed steps, each in the code once.
    if re.match(r'\w+ w?sp,', text):
        moved = re.fullmatch(r'(add|sub) sp, (?:sp|x29), #(0x[0-9a-f]+)', text)
        require(moved, 'stack', text)
        frame[inside] += int(moved[2], 16) if moved[1] == 'sub' else 0
    below = re.search(r'\[sp\]?, #-(0x[0-9a-f]+)', text)
    frame[inside] += int(below[1], 16) if below else 0

deepest = {}
for f in acyclic(calls_of, 'the library'):
    deepest[f] = frame[f] + max((deepest[g] for g in calls_of[f]), default=0)
require(max(deepest.values()) < 4096, 'stack of', max(deepest.values()), 'bytes')
print('Library: %d instructions, no trap, no way out but return, at most %d bytes of stack.'
      % (len(seen), max(deepest.values())))
PY

# Part 3. The slices that the boundary makes of the caller's pointers, for all
# pointers and lengths that SPEC.md allows. The two functions of core that
# make them are replaced by checks of what they are asked for.
cat shuttle.rs - > "$work/kani/shuttle.rs" <<'RS'
#[cfg(kani)]
mod lent {
    // The C interface. The state is any 96 bytes.
    type Bytes = [[u8; 2]; 48];
    const SET: unsafe extern "C" fn(&mut Bytes, *const u8, u32) -> i32 = super::ds_set;
    const PULL: unsafe extern "C" fn(&mut Bytes, *const u8, u32, *mut u8, u32) -> i32 = super::ds_pull;
    const _: unsafe extern "C" fn(&mut Bytes, u16) -> i32 = super::ds_dip;

    /// Address and size of what the caller lends to a call.
    static mut P: (usize, usize) = (0, 0);
    static mut Q: (usize, usize) = (0, 0);

    fn region() -> (usize, usize) {
        let (at, len): (usize, u32) = (kani::any(), kani::any());
        kani::assume(len <= 2_147_483_647 && (at != 0 || len == 0));
        (at, len as usize)
    }

    // Core itself also makes empty slices with these two.
    unsafe fn read<'a, T>(at: *const T, len: usize) -> &'a [T] {
        let asked = (at.addr(), len * size_of::<T>());
        assert!(asked.0 != 0 && (asked.1 == 0 || asked == unsafe { P }));
        &[]
    }

    unsafe fn write<'a, T>(at: *mut T, len: usize) -> &'a mut [T] {
        let asked = (at.addr(), len * size_of::<T>());
        assert!(asked.0 != 0 && (asked.1 == 0 || asked == unsafe { Q }));
        if asked.1 != 0 {
            unsafe { Q = (0, 0) }; // no second time
        }
        &mut []
    }

    #[kani::proof]
    #[kani::stub(core::slice::from_raw_parts, read)]
    #[kani::stub(core::slice::from_raw_parts_mut, write)]
    fn set() {
        let p = region();
        unsafe {
            P = p;
            SET(&mut [[0; 2]; 48], p.0 as *const u8, p.1 as u32);
        }
    }

    #[kani::proof]
    #[kani::stub(core::slice::from_raw_parts, read)]
    #[kani::stub(core::slice::from_raw_parts_mut, write)]
    fn pull() {
        let (p, q) = (region(), region());
        unsafe {
            (P, Q) = (p, q);
            PULL(&mut [[0; 2]; 48], p.0 as *const u8, p.1 as u32, q.0 as *mut u8, q.1 as u32);
        }
    }
}
RS
if ! (cd "$work/kani" && RUSTFLAGS=--edition=2024 kani shuttle.rs -Z stubbing -Z unstable-options --harness-timeout 120s) > "$work/kani/log" 2>&1 ||
    ! grep -qx 'Complete - 2 successfully verified harnesses, 0 failures, 2 total.' "$work/kani/log"; then
    grep -E '^error|^Failed Checks|^VERIFICATION|^Complete|imeout|timed out' "$work/kani/log" >&2 ||
        tail -n 20 "$work/kani/log" >&2
    echo 'unproved: that the boundary uses only what the caller lends' >&2
    exit 1
fi
echo 'Boundary: only the bytes that the caller lends, for every pointer and length.'

mv "$work/shuttle.dylib" shuttle.dylib
echo 'Verified and installed shuttle.dylib.'
