#!/bin/sh
# Builds shuttle.dylib from shuttle.rs and shows that no call of it makes an
# invalid access, stops the process or runs forever. NOTES.md has the argument.
# The status is 0, and the library is put in place, only if all of it is shown.
set -eu
cd "$(dirname "$0")"
export LC_ALL=C RUSTUP_TOOLCHAIN=1.100.1
build=$(mktemp -d "$PWD/.verify.XXXXXX")
trap 'rm -rf "$build"' EXIT
trap 'exit 1' HUP INT TERM

version() {
    found=$("$1" --version) || { echo "NOT SHOWN: no $1"; exit 1; }
    case "$found" in
        "$2"*) echo "${found%%
*}" ;;
        *) echo "NOT SHOWN: need $2, found $found"; exit 1 ;;
    esac
}
version rustc 'rustc 1.100.1 '
version kani 'Kani Rust Verifier 0.68.0'
version clang 'Apple clang version '

# The two commands of the release build, as in NOTES.md.
rustc --edition=2024 --crate-type=lib --crate-name=shuttle --emit=obj \
    -C opt-level=3 -C llvm-args=-unroll-runtime=false -C codegen-units=1 \
    -C overflow-checks=yes -C debug-assertions=no -C panic=abort \
    -C jump-tables=no shuttle.rs -o "$build/shuttle.o"
clang -dynamiclib -arch arm64 -Wl,-install_name,@rpath/shuttle.dylib \
    "$build/shuttle.o" -o "$build/shuttle.dylib" ||
    { echo 'NOT SHOWN: the library needs something from outside, such as a panic'; exit 1; }

# What the compiler makes of the same source before it optimizes, and every
# place where the source has unsafe code (which -F turns into errors).
rustc --edition=2024 --crate-type=lib --crate-name=shuttle --emit=mir \
    -C opt-level=0 -C codegen-units=1 \
    -C overflow-checks=yes -C debug-assertions=no -C panic=abort \
    -C jump-tables=no shuttle.rs -o "$build/shuttle.mir"
if rustc --edition=2024 --crate-type=lib --crate-name=shuttle --emit=metadata \
    -C debug-assertions=no -C panic=abort -F unsafe_code --error-format=json \
    shuttle.rs -o "$build/shuttle.rmeta" 2> "$build/unsafe.json"
then echo 'NOT SHOWN: the unsafe code was not listed'; exit 1; fi

cat > "$build/check.py" <<'PY'
import json
import re
import struct
import subprocess
import sys
from pathlib import Path

BUILD = Path(sys.argv[1])
EXPORTS = {
    'ds_set': ['*mut u8', '*const u8', 'u32'],
    'ds_pull': ['*mut u8', '*const u8', 'u32', '*mut u8', 'u32'],
    'ds_dip': ['*mut u8', 'u16'],
}


def require(ok, why):
    if not ok:
        sys.exit('NOT SHOWN: ' + str(why))


# ---------------------------------------------------------------- the library
# Every instruction in it is of a kind that can't trap, control stays inside
# it, and it has no writable memory of its own.

LOAD_COMMANDS = {
    0x2: 'SYMTAB', 0xb: 'DYSYMTAB', 0xc: 'LOAD_DYLIB', 0xd: 'ID_DYLIB',
    0x19: 'SEGMENT_64', 0x1b: 'UUID', 0x1d: 'CODE_SIGNATURE',
    0x26: 'FUNCTION_STARTS', 0x29: 'DATA_IN_CODE', 0x2a: 'SOURCE_VERSION',
    0x32: 'BUILD_VERSION', 0x80000022: 'DYLD_INFO_ONLY',
    0x80000033: 'DYLD_EXPORTS_TRIE', 0x80000034: 'DYLD_CHAINED_FIXUPS',
}
READ_ONLY = {'__text', '__const', '__literal4', '__literal8', '__literal16',
             '__unwind_info', '__eh_frame'}


def signed(value, bits):
    return value - (1 << bits) if value >> (bits - 1) else value


def instruction(w, pc):
    """What a word does: (kind, target, bytes by which it lowers sp).

    The cases are those of "Top-level encodings for A64" in the Arm
    Architecture Reference Manual. What isn't listed is refused.
    """
    group = w >> 25 & 15
    rd, rn = w & 31, w >> 5 & 31
    if group in (8, 9):  # Data processing, immediate.
        kind = w >> 23 & 7
        require(kind != 3, 'tag instruction at %#x' % pc)
        if kind == 2 and rd == 31 and not w >> 29 & 1:  # add or sub to sp
            require(rn == 31, 'sp from another register at %#x' % pc)
            amount = (w >> 10 & 0xfff) << (12 if w >> 22 & 1 else 0)
            return 'next', None, amount if w >> 30 & 1 else -amount
        require(not (kind == 4 and rd == 31 and w >> 29 & 3 != 3),
                'sp from a logical operation at %#x' % pc)
        return 'next', None, 0
    if group in (5, 13):  # Data processing, register. Division never traps.
        require(not (w & 0x1fe00000 == 0x0b200000 and rd == 31 and not w >> 29 & 1),
                'sp moves by a variable amount at %#x' % pc)
        require(w & 0xffff0000 != 0xdac10000, 'pointer authentication at %#x' % pc)
        return 'next', None, 0
    if group in (7, 15):  # Vector and floating point. Exceptions are masked.
        return 'next', None, 0
    if group in (10, 11):  # Branches, exceptions and system instructions.
        if w == 0xd65f03c0:
            return 'return', None, 0
        if w == 0xd503201f:  # nop
            return 'next', None, 0
        if w & 0x7c000000 == 0x14000000:
            return ('call' if w >> 31 else 'jump',
                    pc + 4 * signed(w & 0x3ffffff, 26), 0)
        if w & 0xff000010 == 0x54000000 or w & 0x7e000000 == 0x34000000:
            return 'branch', pc + 4 * signed(w >> 5 & 0x7ffff, 19), 0
        if w & 0x7e000000 == 0x36000000:
            return 'branch', pc + 4 * signed(w >> 5 & 0x3fff, 14), 0
        require(False, 'trap, system instruction or indirect branch %08x at %#x' % (w, pc))
    if group in (4, 6, 12, 14):  # Loads and stores.
        form = w >> 27 & 7
        vector = w >> 26 & 1
        if form == 5:  # pair
            mode = w >> 23 & 3
            scale = 2 + (w >> 30) if vector else (3 if w >> 31 else 2)
            if mode & 1 and rn == 31:
                return 'next', None, -signed(w >> 15 & 0x7f, 7) << scale
            return 'next', None, 0
        if form == 7:  # one register
            if w >> 24 & 1:
                return 'next', None, 0
            how = w >> 10 & 3
            if w >> 21 & 1:
                require(how == 2, 'atomic or signed load %08x at %#x' % (w, pc))
                return 'next', None, 0
            require(how != 2, 'unprivileged access %08x at %#x' % (w, pc))
            if how & 1 and rn == 31:
                return 'next', None, -signed(w >> 12 & 0x1ff, 9)
            return 'next', None, 0
        if form == 3 and not w >> 24 & 1:  # from the constants
            return 'next', None, 0
        if form == 1 and vector and not w >> 31:  # structures
            require(not (w >> 23 & 1 and rn == 31), 'sp moves at %#x' % pc)
            return 'next', None, 0
    require(False, 'unclassified instruction %08x at %#x' % (w, pc))


def check_library(path):
    data = path.read_bytes()
    magic, cpu, _, kind, count = struct.unpack_from('<5I', data)
    require((magic, cpu, kind) == (0xfeedfacf, 0x0100000c, 6), 'not an Arm64 dylib')
    sections, entries, exported, at = {}, {}, set(), 32
    for _ in range(count):
        command, size = struct.unpack_from('<2I', data, at)
        require(command in LOAD_COMMANDS, 'load command %#x' % command)
        name = LOAD_COMMANDS[command]
        if name == 'SEGMENT_64':
            maximum, initial, number = struct.unpack_from('<3I', data, at + 56)
            require(not (maximum | initial) & 2, 'the library has writable memory')
            for i in range(number):
                raw = struct.unpack_from('<16s16s2QI', data, at + 72 + 80 * i)
                section = raw[0].rstrip(b'\0').decode()
                require(section in READ_ONLY, 'section ' + section)
                sections[section] = (len(sections) + 1,) + raw[2:]
        elif name == 'LOAD_DYLIB':
            library = data[at + struct.unpack_from('<I', data, at + 8)[0]:at + size]
            require(library.rstrip(b'\0') == b'/usr/lib/libSystem.B.dylib', library)
        elif name == 'SYMTAB':
            table, number, strings, _ = struct.unpack_from('<4I', data, at + 8)
            for i in range(number):
                where, sort, section, _, value = struct.unpack_from('<IBBHQ', data, table + 16 * i)
                symbol = data[strings + where:data.index(b'\0', strings + where)].decode()
                if sort & 0xe0:
                    continue  # for debuggers
                require(sort & 0xe == 0xe, 'the library needs ' + symbol)
                if section == sections['__text'][0]:
                    entries[value] = symbol
                if sort & 1:
                    exported.add(symbol)
        at += size
    require(exported == {'_' + name for name in EXPORTS}, 'exports %s' % sorted(exported))

    _, start, size, offset = sections['__text']
    require(size % 4 == 0 and start in entries, 'layout of the code')
    code = {start + i: instruction(struct.unpack_from('<I', data, offset + i)[0], start + i)
            for i in range(0, size, 4)}
    bounds = sorted(entries) + [start + size]
    frames = {}
    for entry, end in zip(bounds, bounds[1:]):
        # The distance of sp from its value at entry is the same however an
        # instruction is reached, so loops can't use up the stack.
        depth, todo, calls = {}, [(entry, 0)], []
        while todo:
            pc, low = todo.pop()
            require(entry <= pc < end, 'control leaves %s at %#x' % (entries[entry], pc))
            if pc in depth:
                require(depth[pc] == low, 'uneven stack at %#x' % pc)
                continue
            depth[pc] = low
            kind, target, change = code[pc]
            require(low + change >= 0, 'stack of the caller at %#x' % pc)
            if kind == 'return':
                require(low == 0, 'uneven stack at %#x' % pc)
                continue
            if kind == 'call' or kind == 'jump' and not entry < target < end:
                require(target in entries, 'call to %#x' % target)
                require(kind == 'call' or low == 0, 'uneven stack at %#x' % pc)
                calls.append((target, low))
                if kind == 'jump':
                    continue
            elif target is not None:
                todo.append((target, low))
                if kind == 'jump':
                    continue
            todo.append((pc + 4, low + change))
        frames[entry] = max(depth.values()), calls

    def stack(entry, above):
        require(entry not in above, 'recursion in the library')
        own, calls = frames[entry]
        return max([own] + [low + stack(to, above | {entry}) for to, low in calls])

    worst = max(stack(entry, frozenset()) for entry in entries)
    print('Library: %d instructions, none can trap or leave it. No writable data, '
          'no imports. At most %d bytes of stack.' % (len(code), worst))


# ----------------------------------------------------------------- the source

def without_text(source):
    """The source with comments and literals blanked out, byte for byte."""
    token = re.compile(
        r'//[^\n]*|/\*|\b[bc]?r(#*)".*?"\1|\b[bc]?"(?:\\.|[^"\\])*"|"(?:\\.|[^"\\])*"'
        r"|'(?:\\(?:x..|u\{[^}]*\}|.)|[^'\\])'", re.S)
    out, at = [], 0
    while True:
        found = token.search(source, at)
        if not found:
            return ''.join(out) + source[at:]
        end = found.end()
        if found.group() == '/*':
            level = 1
            while level:
                edge = re.compile(r'/\*|\*/').search(source, end)
                require(edge, 'open comment')
                level += 1 if edge.group() == '/*' else -1
                end = edge.end()
        out += [source[at:found.start()], re.sub(r'[^\n]', ' ', source[found.start():end])]
        at = end


def bodies(source):
    """(name, start, end) of each fn with a body."""
    for found in re.finditer(r'\bfn\s+(\w+)', source):
        level, at = 0, found.end()
        while source[at] not in '{;' or level:
            level += {'(': 1, '[': 1, ')': -1, ']': -1}.get(source[at], 0)
            at += 1
        if source[at] == '{':
            level = 1
            while level:
                at += 1
                level += {'{': 1, '}': -1}.get(source[at], 0)
            yield found.group(1), found.start(), at + 1


# ---------------------------------------------------------------- termination
# The compiler's MIR has no loop statements left, only blocks and jumps, with
# macros expanded and each callee and iterator type spelled out.

# Iterators of core that always end, that end if their first argument does, and
# that may not end but always finish a step.
ENDING = set('''Range RangeInclusive Iter IterMut IntoIter Chunks ChunksMut
    ChunksExact ChunksExactMut RChunks RChunksMut RChunksExact RChunksExactMut
    Windows ArrayWindows Once Empty RepeatN'''.split())
ADAPTING = set('''Copied Cloned Enumerate Rev Skip StepBy Peekable Fuse Map Filter
    FilterMap Inspect TakeWhile SkipWhile MapWhile Scan'''.split())
STEADY = set('Repeat RangeFrom RepeatWith Successors FromFn'.split())
# Methods that only wrap an iterator or take one step of it.
LAZY = set('''next by_ref zip enumerate map copied cloned take skip step_by rev filter
    filter_map take_while skip_while map_while inspect peekable fuse scan chain
    size_hint'''.split())
TRAITS = set('''From Into TryFrom TryInto Clone Default PartialEq Eq PartialOrd Ord
    Index IndexMut AsRef AsMut Borrow BorrowMut IntoIterator Try FromResidual Deref
    DerefMut Not Neg Add Sub Mul Div Rem BitAnd BitOr BitXor Shl Shr AddAssign
    SubAssign MulAssign DivAssign RemAssign BitAndAssign BitOrAssign BitXorAssign
    ShlAssign ShrAssign'''.split())
MODULES = set('''num slice array char option result cmp mem iter ops convert Option
    Result Range RangeInclusive Wrapping Saturating'''.split())
# These don't return. The library shows that no call of them is left in it.
PANICS = re.compile(r'panicking::|panic(_\w+)?$|fmt::|Arguments::')


def close(text, at):
    """The index of the bracket that closes the one at `at`."""
    level = 0
    for i in range(at, len(text)):
        level += {'<': 1, '(': 1, '[': 1, '{': 1, '>': -1, ')': -1, ']': -1, '}': -1}.get(text[i], 0)
        if level == 0:
            return i
    require(False, 'brackets in ' + text)


def split(text, by=', '):
    parts, level, at = [''], 0, 0
    while at < len(text):
        if level == 0 and text.startswith(by, at):
            parts.append('')
            at += len(by)
            continue
        level += {'<': 1, '(': 1, '[': 1, '{': 1, '>': -1, ')': -1, ']': -1, '}': -1}.get(text[at], 0)
        parts[-1] += text[at]
        at += 1
    return [part for part in parts if part]


def generic(kind):
    """The last name in the path of a type, and its arguments."""
    at = kind.find('<')
    if at < 0:
        return kind.split('::')[-1], []
    return kind[:at].split('::')[-1], split(kind[at + 1:close(kind, at)])


def ends(kind):
    if kind.startswith('&mut '):  # borrowed for as long as the loop runs
        return ends(kind[5:])
    name, args = generic(kind)
    if name == 'Zip':
        return any(ends(a) and (ends(b) or steady(b)) for a, b in (args, args[::-1]))
    if name == 'Take':
        return ends(args[0]) or steady(args[0])
    if name == 'Chain':
        return all(map(ends, args))
    return name in ENDING or name in ADAPTING and ends(args[0])


def steady(kind):
    return generic(kind)[0] in STEADY


def qualified(callee):
    """(type, trait, method) of `<type as trait>::method`."""
    if not callee.startswith('<'):
        return None
    end = close(callee, 0)
    parts = split(callee[1:end], ' as ')
    if len(parts) != 2:
        return None
    return parts[0], generic(parts[1])[0], callee[end + 3:].split('::<')[0]


def library_call_ends(callee):
    """Whether this function of core returns or panics, if closures given to it do."""
    call = qualified(callee)
    if call:
        kind, trait, method = call
        if trait in ('Iterator', 'DoubleEndedIterator', 'ExactSizeIterator'):
            return ends(kind) or steady(kind) and method in LAZY
        if trait in ('Fn', 'FnMut', 'FnOnce'):
            return kind.lstrip('&').startswith('{closure@')
        return trait in TRAITS
    path = re.sub(r'^(core|std)::', '', callee)
    return (path.split('::')[0] in MODULES or PANICS.match(path)
            or re.match(r'hint::black_box\b|ptr::(mut|const)_ptr::<impl ', path))


class Function:
    def __init__(self, name, args, result):
        self.name, self.args, self.result = name, args, result
        self.text, self.blocks, self.next, self.calls = [], {}, {}, {}

    def finish(self):
        for block, lines in self.blocks.items():
            require(lines, 'empty block in ' + self.name)
            last = lines[-1]
            if last in ('return;', 'unreachable;'):
                self.next[block] = []
                continue
            found = re.match(r'(.*) -> (bb\d+|\[.*\]|unwind \w+);$', last)
            require(found, 'unknown step in %s: %s' % (self.name, last))
            step, targets = found.groups()
            self.next[block] = re.findall(r'\bbb\d+\b', targets)
            if step == 'goto' or re.match(r'(switchInt|assert|drop)\(', step):
                continue
            found = re.match(r'(.+?) = (.+)\)$', step)
            require(found, 'unknown step in %s: %s' % (self.name, last))
            call = found.group(2) + ')'
            level = 0
            for at in range(len(call) - 1, -1, -1):
                level += {')': 1, '(': -1}.get(call[at], 0)
                if level == 0:
                    break
            self.calls[block] = found.group(1), call[:at], call[at + 1:-1]


def functions(mir):
    result, current, block, skipping = {}, None, None, False
    for line in mir.splitlines():
        line = re.sub(r'"(?:\\.|[^"\\])*"', '""', line)
        line = re.sub(r"'(?:\\[^']*|[^'\\])'", "''", line)
        line = re.sub(r"'\w+(, )?", '', line).replace('::<>', '').replace('->', '\x01')
        if skipping:
            skipping = line != '}'
        elif current is None:
            if not line or line.startswith('//'):
                continue
            if re.match(r'(const|static|alloc\d+)\b', line):
                skipping = line.endswith('{')
                continue
            require(line.startswith('fn ') and line.endswith(' {'), 'unknown item: ' + line)
            at = re.search(r'\((?=_1: |\) )', line).start()
            end = close(line, at)
            args = [arg.split(': ', 1)[1] for arg in split(line[at + 1:end])]
            current = Function(line[3:at], args, line[end + 4:-2].strip())
            require(current.name not in result, 'two functions ' + current.name)
            result[current.name] = current
        elif line == '}':
            current.finish()
            current = None
        elif re.match(r'    bb\d+: \{$', line):
            block = line.split(':')[0].strip()
            current.blocks[block] = []
        elif line == '    }':
            block = None
        elif block:
            current.blocks[block].append(line.strip().replace('\x01', '->'))
            current.text.append(line)
        elif not re.match(r' +(debug|scope) ', line):
            current.text.append(line)
    return result


def circles(nodes, following):
    """The strongly connected parts that have a circle."""
    def reach(start):
        seen, todo = set(), [start]
        while todo:
            for to in following[todo.pop()]:
                if to in nodes and to not in seen:
                    seen.add(to)
                    todo.append(to)
        return seen

    reached = {node: reach(node) for node in nodes}
    parts = {frozenset(to for to in reached[node] if node in reached[to])
             for node in nodes if node in reached[node]}
    return sorted(parts, key=sorted)


def mentions(line, local):
    return re.search(r'(?<!\w)%s(?!\w)' % local, line)


def step_of_loop(function, part):
    """A block of this circle that can be reached only finitely often.

    It takes the next item of an iterator that ends. Nothing else in the circle
    touches this iterator, and the circle is left when there is no next item.
    """
    lines = [line for block in part for line in function.blocks[block]]
    for block in sorted(part):
        target, callee, args = function.calls.get(block, ('', '', ''))
        call = qualified(callee)
        if not call or call[1:] != ('Iterator', 'next') or not ends(call[0]):
            continue
        reference = args.split(' ')[-1]
        found = [re.fullmatch(r'%s = &mut (_\d+);' % reference, line) for line in function.blocks[block]]
        found = [match.group(1) for match in found if match]
        if len(found) != 1:
            continue
        others = [line for line in lines
                  if mentions(line, found[0]) and line != '%s = &mut %s;' % (reference, found[0])
                  or mentions(line, reference) and line not in function.blocks[block]]
        after = function.next[block]
        if others or len(after) != 1:
            continue
        test = re.fullmatch(r'(_\d+) = discriminant\(%s\);\nswitchInt\(move \1\) -> \[(.*)\];'
                            % re.escape(target), '\n'.join(function.blocks[after[0]]))
        arms = dict(arm.split(': ') for arm in test.group(2).split(', ')) if test else {}
        if test and arms.get('0', arms['otherwise']) not in part:  # 0 is None
            return block
    return None


def check_termination(source, mir):
    word = re.search(r'\b(cfg\w*|impl|trait|dyn|union)\b', source)
    require(not word, 'the source has `%s`' % (word and word.group()))
    known = functions(mir)
    loops = 0
    edges = {}
    closures = {kind: name for name, function in known.items() for arg in function.args[:1]
                for kind in re.findall(r'\{closure@[^}]*\}', arg) if '{closure#' in name}
    for name, function in known.items():
        text = '\n'.join(function.text)
        require(not re.search(r'FnPointer|\bdyn\b', text), 'function pointer in ' + name)
        for _, callee, _ in function.calls.values():
            require(not re.search(r'::cast_mut\b', callee), 'write access from a *const in ' + name)
            require(callee.split('::<')[0] in known or library_call_ends(callee),
                    '%s calls %s, which is not known to end' % (name, callee))
        kinds = dict(re.findall(r'\blet (?:mut )?(_\d+): (.*);', text))
        kinds.update(('_%d' % i, arg) for i, arg in enumerate(function.args, 1))
        for place in re.findall(r'= (.*) as \*mut .* \(PtrToPtr\);', text):
            require(kinds.get(place.split(' ')[-1], '').startswith('*mut '),
                    'write access from a *const in ' + name)
        edges[name] = {to for to in known if '{' not in to and
                       re.search(r'(?<![\w:.])%s(?!\w|::(?!<))' % re.escape(to), text)}
        edges[name] |= {closures[kind] for kind in re.findall(r'\{closure@[^}]*\}', text)
                        if closures.get(kind, name) != name}
        todo = circles(set(function.blocks), function.next)
        while todo:
            part = todo.pop()
            block = step_of_loop(function, part)
            require(block, 'a loop in %s is not over an iterator that ends' % name)
            loops += 1
            todo += circles(part - {block}, function.next)
    parts = circles(set(known), edges)
    require(not parts, 'recursion through %s' % [sorted(part) for part in parts])
    print('Source: %d functions, none recursive. Each of the %d loops steps through '
          'an iterator that ends.' % (len(known), loops))
    return known, edges


# ------------------------------------------------------------------- boundary
# All unsafe code is in the exports, or in helpers of theirs that take no
# reference, and points at nothing but bytes, so alignment can't matter there.
# Kani runs that code for all lengths, on memory that has just the bytes the
# caller owns. The safe functions called from there are replaced by ones that
# touch any byte they are given.

HARNESS = '''
extern crate std;

/// A live allocation that ends after these n bytes, with any alignment.
fn kani_region(n: usize) -> *mut u8 {
    let skew = kani::any_where(|&skew: &usize| skew < 16);
    let layout = core::alloc::Layout::from_size_align(skew + n, 1).unwrap();
    let base = unsafe { std::alloc::alloc(layout) };
    kani::assume(!base.is_null());
    unsafe { base.add(skew) }
}

/// The same, but null or any live byte if there are no bytes.
fn kani_buffer(n: u32, live: *mut u8) -> *mut u8 {
    if n > 0 {
        kani_region(n as usize)
    } else if kani::any() {
        core::ptr::null_mut()
    } else {
        unsafe { live.add(kani::any_where(|&i: &usize| i < 96)) }
    }
}

fn kani_read<T: ?Sized>(given: &T) {
    // No reference is null, not even one to nothing.
    assert!(!(&raw const *given).cast::<u8>().is_null());
    let i: usize = kani::any();
    if i < size_of_val(given) {
        let byte = unsafe { (&raw const *given).cast::<u8>().add(i).read() };
        kani::assume(byte == kani::any());
    }
}

fn kani_write<T: ?Sized>(given: &mut T) {
    kani_read(given);
    let i: usize = kani::any();
    if i < size_of_val(given) {
        unsafe { (&raw mut *given).cast::<u8>().add(i).write(kani::any()) };
    }
}
'''


def check_boundary(raw, source, known, edges):
    for name, args in EXPORTS.items():
        require(name in known and known[name].args == args and known[name].result == 'i32',
                'signature of ' + name)
    takes = {name: any('&' in arg or '{closure' in arg for arg in function.args)
             for name, function in known.items()}
    outside, inner, todo = set(), {name: set() for name in EXPORTS}, [(name, name) for name in EXPORTS]
    while todo:
        export, name = todo.pop()
        outside.add(name)
        for to in edges[name]:
            if takes[to]:
                inner[export].add(to)
            else:
                todo.append((export, to))
    inside, todo = set(), [to for some in inner.values() for to in some]
    while todo:
        name = todo.pop()
        if name not in inside:
            inside.add(name)
            todo += edges[name]

    for name in outside:
        text = '\n'.join(known[name].args + known[name].text)
        for kind in re.findall(r'(?:\*(?:mut|const)|NonNull<) ?([^,;()<>\n]*(?:; \d+\]+)*)', text):
            require(re.fullmatch(r'\[*u8(; \d+\]|\])*', kind), 'pointer to %s in %s' % (kind, name))

    ranges = list(bodies(source))
    last = lambda name: name.split('::')[-1]
    places = 0
    for line in (BUILD / 'unsafe.json').read_text().splitlines():
        message = json.loads(line)
        code = (message.get('code') or {}).get('code')
        if code != 'unsafe_code':
            require(message['level'] != 'error' or message['message'].startswith('aborting due to'),
                    message['message'])
            continue
        if message['message'] in ('declaration of an `unsafe` function',
                                  'usage of the unsafe `no_mangle` attribute'):
            continue
        require(message['message'] == 'usage of an `unsafe` block', message['message'])
        for span in message['spans']:
            require(not span['expansion'], 'unsafe code in a macro')
            around = [name for name, start, end in ranges if start <= span['byte_start'] < end]
            require(around, 'unsafe code outside of a function')
            name = around[-1]
            require(name in map(last, outside) and name not in map(last, inside),
                    'unsafe code in ' + name)
            places += 1

    harness = [HARNESS]
    for name, args in EXPORTS.items():
        stubs = []
        for to in sorted(inner[name]):
            paths = {re.sub(r'\s', '', path) for one, start, end in ranges if one in map(last, outside)
                     for path in re.findall(r'((?:\w+\s*::\s*)*\w+)\s*\(', source[start:end])
                     if last(re.sub(r'\s', '', path)) == last(to)}
            require(len(paths) == 1, 'the path of %s: %s' % (to, sorted(paths)))
            stub = 'kani_%s_%d' % (name, len(stubs))
            stubs.append('#[kani::stub(%s, %s)]\n' % (paths.pop(), stub))
            function = known[to]
            harness.append('fn %s(%s) -> %s {\n%s    kani::any()\n}\n' % (
                stub, ', '.join('a%d: %s' % one for one in enumerate(function.args)), function.result,
                ''.join('    kani_%s(a%d);\n' % ('write' if arg.startswith('&mut ') else 'read', i)
                        for i, arg in enumerate(function.args) if arg.startswith('&'))))
        lengths = args.count('u32')
        call = {'ds_set': 's, p, n', 'ds_pull': 's, p, n, q, cap', 'ds_dip': 's, kani::any()'}[name]
        harness.append('#[kani::proof]\n#[kani::unwind(2)]\n%sfn check_%s() {\n' % (''.join(stubs), name)
                       + '    let export: unsafe extern "C" fn(%s) -> i32 = %s;\n' % (', '.join(args), name)
                       + '    let n = kani::any_where(|&n: &u32| n <= 0x7fff_ffff);\n'
                         '    let cap = kani::any_where(|&n: &u32| n <= 0x7fff_ffff);\n'
                         '    let s = kani_region(96);\n'
                       + '    let p = kani_buffer(n, s);\n' * (lengths > 0)
                       + '    let q = kani_buffer(cap, s);\n' * (lengths > 1)
                       # Whichever byte of p is looked at, it stays as it was.
                       + ('    let i = kani::any_where(|&i: &u32| n == 0 || i < n) as usize;\n'
                          '    let before = if n > 0 { unsafe { p.add(i).read() } } else { 0 };\n') * (lengths > 0)
                       + '    unsafe { export(%s) };\n' % call
                       + '    assert!(n == 0 || before == unsafe { p.add(i).read() });\n' * (lengths > 0)
                       + '    kani::cover!(n > 0 && cap > 0);\n}\n')
    (BUILD / 'boundary.rs').write_text(raw + '\n'.join(harness), encoding='utf-8')
    try:
        run = subprocess.run(['kani', 'boundary.rs', '-Z', 'stubbing', '--output-format', 'terse'],
                             cwd=BUILD, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                             text=True, timeout=900)
    except subprocess.TimeoutExpired:
        require(False, 'Kani took too long')
    said = run.stdout
    if (run.returncode or 'Complete - 3 successfully verified harnesses, 0 failures, 3 total.' not in said
            or said.count('VERIFICATION:- SUCCESSFUL') != 3
            or said.count(' ** 1 of 1 cover properties satisfied') != 3):
        print(said[-6000:])
        require(False, 'Kani does not prove the boundary')
    print('Boundary: %d unsafe blocks. Kani proves the exports for all lengths.' % places)


raw = Path('shuttle.rs').read_text(encoding='utf-8')
# Offsets are in bytes, hence one character for each.
source = without_text(raw.encode('utf-8').decode('latin-1'))
check_library(BUILD / 'shuttle.dylib')
known, edges = check_termination(source, (BUILD / 'shuttle.mir').read_text(encoding='utf-8'))
check_boundary(raw, source, known, edges)
PY
/usr/bin/python3 -I "$build/check.py" "$build"

mv "$build/shuttle.dylib" shuttle.dylib
echo 'Shown: valid accesses only, no way to stop the process, every call ends. Wrote shuttle.dylib.'
