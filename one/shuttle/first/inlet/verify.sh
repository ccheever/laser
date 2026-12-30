#!/bin/sh
# Build shuttle.dylib from shuttle.rs and show that no call can leave its
# memory, stop the process or run forever. NOTES.md has the argument.
# Needs only shuttle.rs. Exits 0 and installs the library only if all is shown.
set -eu
cd "$(dirname "$0")"
work=$(mktemp -d "$PWD/.verify.XXXXXX")
trap 'rm -rf "$work"' EXIT
trap 'exit 1' HUP INT TERM
rm -f shuttle.dylib  # It comes back only if all is shown.

# The outputs that are read below are those of these versions.
compiler() { tool=$1; shift; RUSTUP_TOOLCHAIN=1.100.1 "$tool" "$@"; }
rust=$(compiler rustc --version)
clippy=$(compiler clippy-driver --version)
prover=$(kani --version)
case $rust in 'rustc 1.100.1 (20ddd0171 '*) ;; *) echo 'unproved: needs Rust 1.100.1'; exit 1;; esac
case $clippy in 'clippy 0.1.100 (20ddd01716 '*) ;; *) echo 'unproved: needs Clippy of Rust 1.100.1'; exit 1;; esac
case $prover in 'Kani Rust Verifier 0.68.0'*) ;; *) echo 'unproved: needs Kani 0.68.0'; exit 1;; esac

cp shuttle.rs "$work/shuttle.rs"
options='--edition=2024 --crate-name=shuttle --crate-type=lib --target=aarch64-apple-darwin
    -C panic=abort -C overflow-checks=yes -C debug-assertions=no'

# 1. The release build. build.sh, if it is there, must give the same library.
compiler rustc $options -C opt-level=3 -C codegen-units=1 \
    --emit=obj "$work/shuttle.rs" -o "$work/shuttle.o"
clang -target arm64-apple-macos13 -dynamiclib -Wl,-install_name,@rpath/shuttle.dylib \
    "$work/shuttle.o" -o "$work/shuttle.dylib"
if [ -e build.sh ]; then
    mkdir "$work/again"
    sh build.sh "$work/again"
    cmp "$work/shuttle.dylib" "$work/again/shuttle.dylib" || { echo 'unproved: build.sh differs'; exit 1; }
fi

# 2. The same source as MIR before optimization, with full paths (therefore the
#    compiler inside of Clippy, without its lints), and every use of unsafe code:
#    force-warn reports it whatever the source allows.
compiler clippy-driver $options -A clippy::all -C opt-level=0 --force-warn unsafe-code --error-format=json \
    --emit=mir "$work/shuttle.rs" -o "$work/shuttle.mir" 2> "$work/lints"

nm -m "$work/shuttle.dylib" > "$work/symbols"
otool -tv "$work/shuttle.dylib" > "$work/text"
otool -l "$work/shuttle.dylib" > "$work/load"
otool -L "$work/shuttle.dylib" > "$work/libraries"

cat > "$work/check.py" <<'PY'
import json
import os
import re
import subprocess
import sys
from pathlib import Path

work = Path(sys.argv[1])
EXPORTS = ('ds_set', 'ds_pull', 'ds_dip')
SYSTEM = {'_memcpy', '_memmove', '_memset', '_bzero'}


def require(ok, why):
    if not ok:
        sys.exit('unproved: ' + str(why))


def read(name):
    return (work/name).read_text()


# ---- The finished library: no panic, abort, trap or unknown instruction. ----

def library():
    sections = re.findall(r'^  sectname (\S+)\n   segname (\S+)$', read('load'), re.M)
    known = {('__text', '__TEXT'), ('__const', '__TEXT'), ('__unwind_info', '__TEXT'),
             ('__literal4', '__TEXT'), ('__literal8', '__TEXT'), ('__literal16', '__TEXT'),
             ('__stubs', '__TEXT'), ('__got', '__DATA_CONST')}
    require(('__text', '__TEXT') in sections, 'no code')
    for section in sections:
        require(section in known, 'section %s,%s' % section[::-1])
    linked = [line.split()[0] for line in read('libraries').splitlines()[1:]]
    require(linked == ['@rpath/shuttle.dylib', '/usr/lib/libSystem.B.dylib'], linked)

    exported = []
    for line in read('symbols').splitlines():
        if (m := re.fullmatch(r'\s+\(undefined\) external (\S+) \(from libSystem\)', line)):
            require(m[1] in SYSTEM, 'the library needs ' + m[1])
        elif (m := re.fullmatch(r'[0-9a-f]+ \(__TEXT,__text\) external (\S+)', line)):
            exported.append(m[1])
        else:
            require(re.fullmatch(r'[0-9a-f]+ \(__TEXT,__(text|const)\) non-external \S+', line), line)
    require(sorted(exported) == sorted('_'+name for name in EXPORTS), exported)

    code, labels = {}, set()
    for line in read('text').splitlines()[2:]:
        if (m := re.fullmatch(r'([0-9a-f]{16})\t(\S+)(?:\t(.*))?', line)):
            code[int(m[1], 16)] = (m[2], (m[3] or '').split(';')[0].strip())
        else:
            require(re.fullmatch(r'\S+:', line), line)
            labels.add(line[:-1])
    require(code and sorted(code) == list(range(min(code), max(code)+4, 4)), 'gap in the code')

    plain = set('''add adds sub subs cmp cmn neg negs ngc ngcs adc adcs sbc sbcs and ands tst bic
        bics orr orn eor eon mvn mov movz movn movk lsl lsr asr ror lslv lsrv asrv rorv extr
        ubfx ubfiz ubfm sbfx sbfiz sbfm bfi bfxil bfm bfc sxtb sxth sxtw uxtb uxth uxtw clz cls
        rbit rev rev16 rev32 mul madd msub mneg smull umull smulh umulh smaddl umaddl smsubl
        umsubl smnegl umnegl udiv sdiv csel csinc csinv csneg cset csetm cinc cinv cneg ccmp
        ccmn adr adrp nop ldr ldrb ldrh ldrsb ldrsh ldrsw ldp ldpsw ldur ldurb ldurh ldursb
        ldursh ldursw ldnp str strb strh stp stur sturb sturh stnp fmov umov smov ld1 ld2 ld3 ld4 ld1r ld2r ld3r ld4r
        st1 st2 st3 st4'''.split())
    vector = re.compile(r'(?:[vqdshb]\d+(?:\.\w+)?(?:\[\d+\])?|[wx](?:\d+|zr)|#\S+|lsl|msl)')
    frame = 0
    for at, (name, operands) in code.items():
        what = '%x: %s %s' % (at, name, operands)
        base = name.split('.')[0]
        if name == 'ret':
            require(operands == '', what)
        elif base in ('b', 'bl', 'cbz', 'cbnz', 'tbz', 'tbnz'):
            target = re.split(r'[, ]+', operands)[-1]
            require(target in labels or re.fullmatch(r'0x[0-9a-f]+', target), what)
            if target not in labels and int(target, 16) not in code:
                # Only the linker's stub for a memory function of the system.
                require(('__stubs', '__TEXT') in sections and base in ('b', 'bl'), what)
        elif base in plain:
            # Frames have a fixed size. The call graph has no cycle (below).
            if re.match(r'sp\b', operands) and base != 'cmp':
                m = re.fullmatch(r'sp, sp, #(0x[0-9a-f]+)', operands)
                require(m and base in ('add', 'sub'), what)
                frame += int(m[1], 16) if base == 'sub' else 0
            if (m := re.search(r'\[sp, #-(0x[0-9a-f]+)\]!$', operands)):
                frame += int(m[1], 16)
        else:
            # Any other instruction must be arithmetic on vector registers.
            require(re.match(r'[vqdshb]\d', operands) and
                    all(vector.fullmatch(part) for part in re.split(r'[,\s{}]+', operands) if part),
                    'instruction ' + what)
    # Execution stays in the code: nothing follows the last instruction.
    require(code[max(code)][0] in ('ret', 'b'), 'the code runs past its end')
    require(frame <= 4096, 'frames of %d bytes' % frame)
    return len(code), frame


# ---- MIR: finite loops, no recursion, no unknown function. ----

INT = r'(?:[ui](?:8|16|32|64|128|size))'


def split(text):
    """Split at the commas outside of all brackets."""
    parts, depth, last = [], 0, 0
    for i, c in enumerate(text):
        if c in '<([{':
            depth += 1
        elif c in ')]}' or c == '>' and text[i-1:i] not in ('-', '='):
            depth -= 1
        elif c == ',' and depth == 0:
            parts.append(text[last:i].strip())
            last = i+1
    return parts + [text[last:].strip()] if text.strip() else []


def finite(kind):
    """Iterator types of core that can only give finitely many items."""
    if re.fullmatch(r'core::ops::(?:Range|RangeInclusive)<%s>' % INT, kind):
        return True
    m = re.fullmatch(r'core::(slice|array|iter)::(\w+)<(.*)>', kind)
    if not m:
        return False
    if m[1] == 'slice':
        return m[2] in ('Iter', 'IterMut', 'Chunks', 'ChunksMut', 'ChunksExact', 'ChunksExactMut',
                        'RChunks', 'RChunksMut', 'RChunksExact', 'RChunksExactMut', 'Windows')
    if m[1] == 'array':
        return m[2] == 'IntoIter'
    return (m[2] in ('Zip', 'Chain', 'Enumerate', 'Rev', 'Take', 'Skip', 'StepBy', 'Copied', 'Cloned', 'Fuse')
            and all(finite(part) for part in split(m[3])))


def ends(callee):
    """Functions of core that end: no closures, no types or traits of this crate
    and, among the methods of iterators, only those on finite ones."""
    if '{' in callee or 'fn(' in callee or 'dyn ' in callee or re.search(r'(?<![\w:])(?!core::)\w+::(?!<)', callee):
        return False
    if re.match(r'core::(?:num::<impl %s>|slice::<impl \[|array::<impl \[|bool::<impl bool>|'
                r'option::Option::<|result::Result::<|mem::(?:take|swap|replace)::<|cmp::(?:min|max)::<|'
                r'ptr::(?:mut|const)_ptr::<impl \*|slice::from_raw_parts(?:_mut)?::<|ops::RangeInclusive::<)' % INT, callee):
        return True
    m = re.fullmatch(r'<(.*) as core::(\w+)::(\w+)(?:<.*>)?>::\w+(?:::<.*>)?', callee)
    if not m:
        return False
    kind, module, trait = m.groups()
    if module == 'iter':
        return finite(kind) or trait == 'IntoIterator' and bool(re.match(r'&|\[', kind))
    return (module, trait) in {
        ('convert', 'From'), ('convert', 'Into'), ('convert', 'TryFrom'), ('convert', 'TryInto'),
        ('convert', 'AsRef'), ('convert', 'AsMut'), ('cmp', 'PartialEq'), ('cmp', 'PartialOrd'),
        ('cmp', 'Ord'), ('ops', 'Index'), ('ops', 'IndexMut'), ('clone', 'Clone'), ('default', 'Default')}


def functions():
    """(name, header, blocks) of all functions. A block is (statements, terminator)."""
    found = []
    text = re.sub(r'^\s*//.*\n', '', read('shuttle.mir'), flags=re.M)
    text = re.sub(r'\bstd::', 'core::', text)  # The names allowed below are the same in both.
    for item in map(str.rstrip, re.split(r'\n(?=\S)', text.strip())):
        if item == '}' or re.match(r'(?:const|static) [^\n]*;$|alloc\d+ ', item):
            continue
        head, _, body = item.partition('\n')
        if re.match(r'const |static |promoted\[', head):
            continue  # Evaluated by the compiler, not by a call.
        m = re.fullmatch(r'fn ([\w:]+)\((.*)\) -> (.*) \{', head)
        require(m, 'function ' + head)
        blocks = {}
        for label, inside in re.findall(r'^    (bb\d+)(?: \(cleanup\))?: \{\n(.*?)^    \}$', body, re.M | re.S):
            lines = [line.strip() for line in inside.splitlines()]
            require(lines and all(line.endswith(';') for line in lines), m[1] + ' ' + label)
            blocks[label] = (lines[:-1], lines[-1])
        require('bb0' in blocks and len(blocks) == len(re.findall(r'^    bb\d+', body, re.M)), head)
        found.append((m[1], m, blocks))
    return found


def flow(name, blocks, local):
    """Successors of each block, functions of this crate that are called, and the
    blocks that take the next item of a finite iterator: {block: (iterator,
    block after its end)}."""
    after, calls, takes = {}, set(), {}
    for label, (lines, last) in blocks.items():
        for line in lines:
            require(not re.search(r'\bfn\(|\bdyn\b|FnPointer', line), 'function pointer in ' + name)
        if last in ('return;', 'unreachable;'):
            after[label] = []
        elif (m := re.fullmatch(r'goto -> (bb\d+);', last)):
            after[label] = [m[1]]
        elif (m := re.fullmatch(r'switchInt\(.*\) -> \[(.*)\];', last)):
            after[label] = re.findall(r': (bb\d+)', m[1])
            require(len(after[label]) == m[1].count(':'), last)
        elif (m := re.fullmatch(r'assert\(.*\) -> \[success: (bb\d+), unwind unreachable\];', last)):
            after[label] = [m[1]]  # The other way is a panic, which is not in the library.
        elif (m := re.fullmatch(r'(_\d+) = (.*?)\(((?:(?:move|copy|const) .*)?)\) -> '
                                r'(?:\[return: (bb\d+), unwind unreachable\]|unwind unreachable);', last)):
            result, callee, arguments, back = m.groups()
            after[label] = [back] if back else []
            if callee.startswith('core::panicking::') and not back:
                continue  # As for assert: library() shows that it cannot happen.
            plain = re.sub(r'::<.*>$', '', callee)
            if plain in local:
                calls.add(plain)
                continue
            require(ends(callee), '%s calls %s' % (name, callee))
            m = re.fullmatch(r'<(.*) as core::iter::Iterator>::next', callee)
            if m and back:
                # `it` is the variable behind the argument, reborrowed in this block.
                it = re.fullmatch(r'(?:move|copy) (_\d+)', arguments)[1]
                for line in reversed(lines):
                    if (r := re.fullmatch(re.escape(it) + r' = &mut (?:\(\*)?(_\d+)\)?;', line)):
                        it = r[1]
                # It must go on by whether there was an item, and nothing else.
                test = blocks[back]
                about = [line for line in test[0] if re.search(result + r'\b', line)]
                d = re.fullmatch(r'(_\d+) = discriminant\(%s\);' % result, test[0][-1] if test[0] else '')
                s = re.fullmatch(r'switchInt\(move (_\d+)\) -> \[0: (bb\d+), 1: (bb\d+), .*\];', test[1])
                if d and s and s[1] == d[1] and len(about) == 1:
                    takes[label] = (it, s[2])
        else:
            require(False, 'terminator %s in %s' % (last, name))
        require(all(b in blocks for b in after[label]), 'block in ' + name)
    return after, calls, takes


def cycles(nodes, after):
    """The strongly connected parts of nodes that contain a cycle (Tarjan)."""
    index, low, stack, parts = {}, {}, [], []

    def visit(v):
        index[v] = low[v] = len(index)
        stack.append(v)
        for w in after[v]:
            if w in nodes and w not in index:
                visit(w)
                low[v] = min(low[v], low[w])
            elif w in stack:
                low[v] = min(low[v], index[w])
        if low[v] == index[v]:
            part = set(stack[stack.index(v):])
            del stack[stack.index(v):]
            if len(part) > 1 or v in after[v]:
                parts.append(part)
    for v in sorted(nodes):
        if v not in index:
            visit(v)
    return parts


def bounded(name, blocks, nodes, after, takes):
    """Each cycle takes an item from a finite iterator that nothing in the cycle
    renews. Take such a step away and what remains must be bounded again."""
    count = 0
    for part in cycles(nodes, after):
        for label in sorted(part):
            if label not in takes:
                continue
            it, none = takes[label]
            uses = [line for b in part for line in blocks[b][0] + [blocks[b][1]]
                    if re.search(re.escape(it) + r'\b', line)]
            if none not in part and len(uses) == 1 and re.fullmatch(r'_\d+ = &mut %s;' % it, uses[0]):
                count += 1 + bounded(name, blocks, part - {label}, after, takes)
                break
        else:
            require(False, 'a loop in %s without a finite iterator' % name)
    return count


def program():
    found = functions()
    local = {name for name, _, _ in found}
    graph, headers, loops = {}, {}, 0
    for name, header, blocks in found:
        after, calls, takes = flow(name, blocks, local)
        loops += bounded(name, blocks, set(blocks), after, takes)
        graph.setdefault(name, set()).update(calls)
        headers[name] = header
    require(set(EXPORTS) <= local, 'the three functions')
    # A function inside of an exported one could hide unsafe code from Kani.
    require(not any(name.startswith(tuple(e+'::' for e in EXPORTS)) for name in local), 'nested function')
    require(not cycles(set(graph), graph), 'recursion')
    return graph, headers, loops


# ---- Unsafe code only inside of the three exported functions. ----

def boundary():
    source = read('shuttle.rs')
    # All tools must see the same code, and the brackets below must be true.
    odd = re.search(r'\b(?:r|br|cr)#*"|\bmacro_rules\b|\binclude\w*!|\bcfg\w*\b', source)
    require(not odd, odd and odd[0])
    # Blank comments and literals, but keep all positions.
    blank = re.sub(r'//[^\n]*|/\*.*?\*/|b?"(?:[^"\\]|\\.)*"|b?\'(?:[^\'\\\n]|\\[^\n]+?)\'',
                   lambda m: re.sub(r'[^\n]', ' ', m[0]), source, flags=re.S)
    inside = set()
    for name in EXPORTS:
        starts = [m.start() for m in re.finditer(r'\bfn\s+%s\b' % name, blank)]
        require(len(starts) == 1, 'one definition of ' + name)
        require(re.search(r'\bextern\s+"C"\s+$', source[:starts[0]]), 'C interface of ' + name)
        i = blank.index('{', starts[0])
        depth = 1
        while depth:
            i += 1
            depth += {'{': 1, '}': -1}.get(blank[i], 0)
        inside.update(range(source.count('\n', 0, starts[0])+1, source.count('\n', 0, i)+2))
    lines = set()
    for line in read('lints').splitlines():
        note = json.loads(line)
        if note.get('code') and note['code']['code'] == 'unsafe_code':
            for span in note['spans']:
                if span['is_primary']:
                    where = range(span['line_start'], span['line_end']+1)
                    text = '\n'.join(source.splitlines()[where[0]-1:where[-1]])
                    require(inside.issuperset(where) or re.fullmatch(r'\s*#\[unsafe\(no_mangle\)\]', text),
                            'unsafe code in line %d' % where[0])
                    if ' block' in note['message']:
                        lines.update(where)
    require(lines, 'no report of unsafe code')
    return ' '.join(map(str, sorted(lines)))


# ---- Kani: the exported functions for all lengths, on regions of exactly the
# ---- allowed size. What they call of the safe code becomes a stand-in that
# ---- reads and writes any byte of all that it is given.

HARNESS = r'''
#[cfg(kani)]
mod boundary {
    extern crate std;
    use self::std::alloc::{Layout, alloc};

    trait Touch {
        fn touch(self);
        fn range(&self) -> (usize, usize, bool);
    }
    /// What the safe code may write shares no byte with its other arguments.
    fn apart(a: (usize, usize, bool), b: (usize, usize, bool)) {
        assert!(a.1 <= b.0 || b.1 <= a.0 || !(a.2 || b.2));
    }
    impl Touch for &[u8] {
        fn range(&self) -> (usize, usize, bool) { (self.as_ptr() as usize, self.as_ptr() as usize + self.len(), false) }
        fn touch(self) {
            assert!(!self.as_ptr().is_null());
            let i: usize = kani::any();
            if i < self.len() { core::hint::black_box(self[i]); }
        }
    }
    impl Touch for &mut [u8] {
        fn range(&self) -> (usize, usize, bool) { (self.as_ptr() as usize, self.as_ptr() as usize + self.len(), true) }
        fn touch(self) {
            assert!(!self.as_ptr().is_null());
            let i: usize = kani::any();
            if i < self.len() { self[i] = kani::any(); }
        }
    }
    impl<const N: usize> Touch for &mut [u8; N] {
        fn touch(self) { self.as_mut_slice().touch() }
        fn range(&self) -> (usize, usize, bool) { (self.as_ptr() as usize, self.as_ptr() as usize + N, true) }
    }
    impl<const N: usize, const M: usize> Touch for &mut [[u8; N]; M] {
        fn touch(self) { self.as_flattened_mut().touch() }
        fn range(&self) -> (usize, usize, bool) { (self.as_ptr() as usize, self.as_ptr() as usize + N * M, true) }
    }
    impl Touch for u8 { fn touch(self) {} fn range(&self) -> (usize, usize, bool) { (0, 0, false) } }
    impl Touch for u16 { fn touch(self) {} fn range(&self) -> (usize, usize, bool) { (0, 0, false) } }
    impl Touch for u32 { fn touch(self) {} fn range(&self) -> (usize, usize, bool) { (0, 0, false) } }
    impl Touch for usize { fn touch(self) {} fn range(&self) -> (usize, usize, bool) { (0, 0, false) } }

    /// Exactly size bytes with any content. For none, null or some live byte.
    fn region(size: usize) -> *mut u8 {
        if size == 0 && kani::any() { return core::ptr::null_mut(); }
        let base = unsafe { alloc(Layout::from_size_align(if size == 0 { 1 } else { size }, 1).unwrap()) };
        kani::assume(!base.is_null());
        base
    }
    fn length() -> u32 { let n = kani::any(); kani::assume(n <= 2_147_483_647); n }
    /// Any one byte of the input, to see that it is not written.
    fn watch(p: *const u8, n: u32) -> (usize, u8) {
        let i: usize = kani::any();
        kani::assume(i < n as usize);
        (i, unsafe { *p.add(i) })
    }

STUBS
    #[kani::proof]
    USE_ds_set
    fn check_ds_set() {
        let (n, s) = (length(), region(96));
        let p = region(n as usize);
        if n == 0 { let _: i32 = unsafe { super::ds_set(s, p, n) }; kani::cover!(p.is_null()); return; }
        let (i, old) = watch(p, n);
        let _: i32 = unsafe { super::ds_set(s, p, n) };
        assert!(unsafe { *p.add(i) } == old);
        kani::cover!(n == 2_147_483_647);
    }
    #[kani::proof]
    USE_ds_pull
    fn check_ds_pull() {
        let (n, cap, s) = (length(), length(), region(96));
        let (p, q) = (region(n as usize), region(cap as usize));
        if n == 0 { let _: i32 = unsafe { super::ds_pull(s, p, n, q, cap) }; kani::cover!(p.is_null() && q.is_null()); return; }
        let (i, old) = watch(p, n);
        let _: i32 = unsafe { super::ds_pull(s, p, n, q, cap) };
        assert!(unsafe { *p.add(i) } == old);
        kani::cover!(n == 2_147_483_647 && cap == 2_147_483_647);
        kani::cover!(q.is_null());
    }
    #[kani::proof]
    USE_ds_dip
    fn check_ds_dip() {
        let _: i32 = unsafe { super::ds_dip(region(96), kani::any::<u16>()) };
        kani::cover!();
    }
}
'''


def prove(graph, headers):
    harness, stubs = HARNESS, {}
    for name in EXPORTS:
        for callee in sorted(graph[name] - set(EXPORTS)):
            if callee not in stubs:
                stub = stubs[callee] = 'stub_%d' % len(stubs)
                kinds = [part.split(': ', 1)[1] for part in split(headers[callee][2])]
                body = ['apart(a%d.range(), a%d.range());' % (i, j) for j in range(len(kinds)) for i in range(j)]
                body += ['a%d.touch();' % i for i in range(len(kinds))]
                harness = harness.replace('STUBS', '    fn %s(%s) -> %s { %s kani::any() }\nSTUBS' % (
                    stub, ', '.join('a%d: %s' % pair for pair in enumerate(kinds)), headers[callee][3], ' '.join(body)))
        harness = harness.replace('USE_' + name, '\n    '.join(
            '#[kani::stub(super::%s, %s)]' % (callee, stubs[callee]) for callee in sorted(graph[name] - set(EXPORTS))))
    (work/'boundary.rs').write_text(read('shuttle.rs') + harness.replace('STUBS\n', ''))
    try:
        run = subprocess.run(['kani', 'boundary.rs', '-Z', 'stubbing', '--default-unwind', '3', '--output-format=terse'],
                             cwd=work, env=dict(os.environ, RUSTFLAGS='--edition=2024'), text=True,
                             stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=600)
    except subprocess.TimeoutExpired:
        require(False, 'Kani needs too long')
    good = 'Complete - 3 successfully verified harnesses, 0 failures, 3 total.'
    # The covers show that the assumptions leave the longest and the empty buffers in.
    covered = sorted(re.findall(r'(\d+) of (\d+) cover properties satisfied', run.stdout))
    if (run.returncode or good not in run.stdout or run.stdout.count('VERIFICATION:- SUCCESSFUL') != 3
            or covered != [('1', '1'), ('2', '2'), ('3', '3')]):
        print(run.stdout[-6000:])
        require(False, 'the C boundary')


size, frame = library()
print('Library: %d known instructions, no panic, trap or outside call, %d bytes of stack.' % (size, frame), flush=True)
graph, headers, loops = program()
print('Source: %d functions without recursion, %d loops, all over finite iterators.' % (len(graph), loops), flush=True)
print('Unsafe code: only in the three exported functions, blocks in lines %s.' % boundary(), flush=True)
prove(graph, headers)
print('Boundary: Kani shows it for every length, null pointers included.', flush=True)
PY
/usr/bin/python3 -I "$work/check.py" "$work"
mv "$work/shuttle.dylib" shuttle.dylib
echo 'Verified. The library is shuttle.dylib.'
