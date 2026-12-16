# A trace of every call the Rust adapter makes to K, with K's answers,
# replayed by K itself. The binding records each call's arguments and
# results while the adapter runs a client whose output already matched
# Rust; the replay makes the same calls on the K source under test and
# refuses any change to a result, an edited slice or an edited memory.
#
# A record is a varint length and a body; length 0 starts a new chunk
# with every memory slot empty. A body is the function's index in the
# sorted ABI names, then each parameter in order:
#   memory (a or b of a stateful entry): slot, then kind 0 (as left),
#     1 (zero-extended to a new length) or 2 (length and sparse words)
#   other slice: length and sparse words (a sparse list is a count and
#     pairs of index gap and value)
#   u32 or u64: varint; i32: zigzag varint
# then the result as a varint and an FNV-1a digest (8 bytes, one word
# per element) of each edited slice and then each edited memory.
import re

STATELESS = {'la_lists_normalize', 'la_lists_space_eq', 'la_lists_hash', 'la_lists_hash_stream'}
SLOTS, CAP, WIDE, BYTES, CHUNK = 6, 4096, 1024, 1024, 12000

def kinds(name, params):
    """params: (name, type, edit) with type in u32 u64 i32 w (u64 slice) b (u8 slice)."""
    out = []
    for p, t, edit in params:
        if t == 'w' and p in ('a', 'b') and name not in STATELESS:
            t = 'm'
        out.append((p, t, edit))
    return out

def rust_signatures(code):
    sigs = {}
    for m in re.finditer(r'pub fn (la_lists_\w+)\((.*?)\) -> Result<(\w+), LaserError> \{', code):
        params = []
        for item in m[2].split(', '):
            p, t = item.split(': ')
            edit = t.startswith('&mut ')
            t = {'&[u64]': 'w', '&mut [u64]': 'w', '&[u8]': 'b', '&mut [u8]': 'b'}.get(t, t)
            params.append((p, t, edit))
        sigs[m[1]] = (kinds(m[1], params), m[3])
    return sigs

def k_signatures(src):
    sigs = {}
    for m in re.finditer(r'(?m)^pub fn (la_lists_\w+)\((.*?)\) -> (\w+):', src):
        params, pending = [], []
        for item in m[2].split(', '):
            edit = item.startswith('edit ')
            item = item.removeprefix('edit ')
            if ': ' not in item:
                pending.append((item, edit))
                continue
            p, t = item.split(': ')
            t = {'Slice[u64]': 'w', 'Slice[u8]': 'b'}.get(t, t)
            for q, e in pending + [(p, edit)]:
                params.append((q, t, e))
            pending = []
        assert not pending, m[0]
        sigs[m[1]] = (kinds(m[1], params), m[3])
    return sigs

RUST_RUNTIME = r'''
#[allow(dead_code)]
pub mod abi_trace {
    use std::cell::RefCell;
    use std::io::Write;
    pub const SLOTS: usize = %(SLOTS)d;
    const CAP: usize = %(CAP)d;
    const WIDE: usize = %(WIDE)d;
    const BYTES: usize = %(BYTES)d;
    const CHUNK: usize = %(CHUNK)d;
    struct Tracer {
        file: std::fs::File,
        slots: Vec<Option<(u64, Vec<u64>)>>,
        clock: u64,
        since: usize,
        // LISTS_ABI_CAP bounds the bytes kept for each entry; a call past
        // it is left out like any call the replay cannot make.
        cap: usize,
        kept: [usize; 64],
    }
    thread_local!(static T: RefCell<Option<Tracer>> = RefCell::new(
        std::env::var_os("LISTS_ABI_TRACE").map(|p| Tracer {
            file: std::fs::OpenOptions::new().append(true).create(true).open(p).unwrap(),
            slots: vec![None; SLOTS],
            clock: 0,
            since: usize::MAX,
            cap: std::env::var("LISTS_ABI_CAP").ok().and_then(|v| v.parse().ok()).unwrap_or(usize::MAX),
            kept: [0; 64],
        })));
    /// The adapter's next memory length. LISTS_GROWTH, for traced runs only,
    /// grows by that many words, so most allocations in K meet a full memory.
    pub fn grow(len: usize, normal: usize) -> usize {
        static STEP: std::sync::OnceLock<Option<usize>> = std::sync::OnceLock::new();
        match STEP.get_or_init(|| std::env::var("LISTS_GROWTH").ok().and_then(|v| v.parse().ok())) {
            Some(step) => len + step,
            None => normal,
        }
    }
    pub fn on() -> bool {
        static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *ON.get_or_init(|| std::env::var_os("LISTS_ABI_TRACE").is_some())
    }
    fn var(b: &mut Vec<u8>, mut v: u64) {
        loop {
            let x = (v & 0x7f) as u8;
            v >>= 7;
            if v == 0 {
                b.push(x);
                return;
            }
            b.push(x | 0x80);
        }
    }
    fn sparse<T: Copy + Into<u64>>(b: &mut Vec<u8>, s: &[T]) {
        var(b, s.len() as u64);
        let nz: Vec<(usize, u64)> = s.iter().map(|&v| v.into()).enumerate().filter(|x| x.1 != 0).collect();
        var(b, nz.len() as u64);
        let mut next = 0;
        for (i, v) in nz {
            var(b, (i - next) as u64);
            var(b, v);
            next = i + 1;
        }
    }
    fn digest(a: &[u64]) -> u64 {
        a.iter().fold(0xcbf29ce484222325u64, |h, &w| (h ^ w).wrapping_mul(0x100000001b3))
    }
    pub enum Out<'a> {
        W(&'a [u64]),
        B(&'a [u8]),
    }
    pub struct Rec {
        buf: Vec<u8>,
        ok: bool,
        used: Vec<usize>,
    }
    impl Rec {
        pub fn new(f: u8) -> Rec {
            T.with(|t| {
                let mut t = t.borrow_mut();
                let t = t.as_mut().unwrap();
                if t.since >= CHUNK {
                    t.file.write_all(&[0]).unwrap();
                    t.slots.iter_mut().for_each(|s| *s = None);
                    t.since = 0;
                }
            });
            Rec { buf: vec![f], ok: true, used: Vec::new() }
        }
        pub fn mem(&mut self, a: &[u64]) -> usize {
            if a.len() > CAP {
                self.ok = false;
                return usize::MAX;
            }
            let used = self.used.clone();
            let (k, kind) = T.with(|t| {
                let mut t = t.borrow_mut();
                let t = t.as_mut().unwrap();
                let mut order: Vec<usize> = (0..SLOTS).filter(|&k| t.slots[k].is_some()).collect();
                order.sort_by_key(|&k| std::cmp::Reverse(t.slots[k].as_ref().unwrap().0));
                let mut found = None;
                for k in order {
                    let s = &t.slots[k].as_ref().unwrap().1;
                    if s.len() > a.len() || (used.contains(&k) && s.len() != a.len()) {
                        continue;
                    }
                    if a[..s.len()] == s[..] && a[s.len()..].iter().all(|&w| w == 0) {
                        found = Some((k, if s.len() == a.len() { 0 } else { 1 }));
                        break;
                    }
                }
                let (k, kind) = found.unwrap_or_else(|| {
                    let free = (0..SLOTS).filter(|k| !used.contains(k));
                    let k = free.min_by_key(|&k| t.slots[k].as_ref().map_or(0, |s| s.0 + 1)).unwrap();
                    (k, 2)
                });
                t.clock += 1;
                t.slots[k] = Some((t.clock, a.to_vec()));
                (k, kind)
            });
            self.used.push(k);
            var(&mut self.buf, k as u64);
            self.buf.push(kind);
            match kind {
                1 => var(&mut self.buf, a.len() as u64),
                2 => sparse(&mut self.buf, a),
                _ => {}
            }
            k
        }
        pub fn w(&mut self, s: &[u64]) {
            self.ok &= s.len() <= WIDE;
            sparse(&mut self.buf, s);
        }
        pub fn b(&mut self, s: &[u8]) {
            self.ok &= s.len() <= BYTES;
            sparse(&mut self.buf, s);
        }
        pub fn u(&mut self, v: u64) {
            var(&mut self.buf, v);
        }
        pub fn i(&mut self, v: i32) {
            var(&mut self.buf, (v.wrapping_shl(1) ^ (v >> 31)) as u32 as u64);
        }
        pub fn finish(mut self, st: u32, ret: u64, outs: &[Out], mems: &[(usize, &[u64])]) {
            T.with(|t| {
                let mut t = t.borrow_mut();
                let t = t.as_mut().unwrap();
                let f = self.buf[0] as usize;
                if !self.ok || st != 0 || t.kept[f] >= t.cap {
                    // The replay never sees this call, so it cannot know
                    // what these memories hold now.
                    for &k in &self.used {
                        t.slots[k] = None;
                    }
                    return;
                }
                var(&mut self.buf, ret);
                for o in outs {
                    let d = match o {
                        Out::W(s) => digest(s),
                        Out::B(s) => digest(&s.iter().map(|&x| x as u64).collect::<Vec<_>>()),
                    };
                    self.buf.extend(d.to_le_bytes());
                }
                for &(k, a) in mems {
                    self.buf.extend(digest(a).to_le_bytes());
                    t.clock += 1;
                    t.slots[k] = Some((t.clock, a.to_vec()));
                }
                let mut head = Vec::new();
                var(&mut head, self.buf.len() as u64);
                head.extend(&self.buf);
                t.file.write_all(&head).unwrap();
                t.since += head.len();
                t.kept[f] += head.len();
            });
        }
    }
}
''' % dict(SLOTS=SLOTS, CAP=CAP, WIDE=WIDE, BYTES=BYTES, CHUNK=CHUNK)

def inject_rust(code):
    """Record every ABI call when LISTS_ABI_TRACE names a file."""
    sigs = rust_signatures(code)
    order = sorted(sigs)
    for name in order:
        params, ret = sigs[name]
        head = re.search(r'pub fn ' + name + r'\(.*?\n    let mut out_ret[^\n]*\n', code, re.S)
        pre = ['    let __on = crate::abi_trace::on();\n']
        pre += [f'    let mut __m_{p} = usize::MAX;\n' for p, t, _ in params if t == 'm']
        pre.append(f'    let mut __r = if __on {{ Some(crate::abi_trace::Rec::new({order.index(name)})) }} else {{ None }};\n')
        pre.append('    if let Some(r) = __r.as_mut() {\n')
        for p, t, _ in params:
            pre.append({'m': f'        __m_{p} = r.mem(&*{p});\n', 'w': f'        r.w(&*{p});\n',
                        'b': f'        r.b(&*{p});\n', 'i32': f'        r.i({p});\n'}.get(t, f'        r.u({p} as u64);\n'))
        pre.append('    }\n')
        code = code[:head.end()] + ''.join(pre) + code[head.end():]
        call = re.compile(r'    let st = unsafe \{ laser_' + name + r'\(.*?\n')
        m = call.search(code, head.start())
        outs = ', '.join(f'crate::abi_trace::Out::{t.upper()}(&*{p})' for p, t, e in params if e and t in 'wb')
        mems = ', '.join(f'(__m_{p}, &*{p})' for p, t, e in params if e and t == 'm')
        post = f'    if let Some(r) = __r {{ r.finish(st, out_ret as u64, &[{outs}], &[{mems}]); }}\n'
        code = code[:m.end()] + post + code[m.end():]
    return code + RUST_RUNTIME, order

def k_replay(src):
    """The K interpreter for a trace, one reader per ABI entry."""
    sigs = k_signatures(src)
    order = sorted(sigs)
    out = [f'''
record LaAbiCursor:
	at: u32

fn la_abi_var(data: Slice[u8], edit c: LaAbiCursor) -> u64:
	facets fuel
	var v: u64=0
	var shift: u64=0
	while c.at<data.len and shift<64:
		let x=data[c.at]
		c.at=c.at+1
		v=v|((as_u64(x)&0x7f)<<shift)
		if x<0x80: return v
		shift=shift+7
	c.at=0xffffffff
	return 0

fn la_abi_i32(data: Slice[u8], edit c: LaAbiCursor) -> i32:
	let z=la_abi_var(data:, edit c:)
	let h=as_u32(z>>1)&0x7fffffff
	if (z&1)==0: return as_i32(h)
	return -as_i32(h)-1

fn la_abi_digest(a: Slice[u64]) -> u64:
	facets fuel
	var h: u64=0xcbf29ce484222325
	for i in 0..<a.len:
		h=(h^a[i])*%0x100000001b3
	return h

// Reads a sparse list into s from 0; returns its length, or past s on error.
fn la_abi_load(data: Slice[u8], edit c: LaAbiCursor, edit s: Slice[u64]) -> u32:
	facets fuel
	let n=la_abi_var(data:, edit c:)
	if n>as_u64(s.len): return s.len+1
	for i in 0..<as_u32(n): s[i]=0
	let k=la_abi_var(data:, edit c:)
	if k>n: return s.len+1
	var at: u64=0
	for j in 0..<as_u32(k):
		at=at+la_abi_var(data:, edit c:)
		if at>=n: return s.len+1
		s[as_u32(at)]=la_abi_var(data:, edit c:)
		at=at+1
	return as_u32(n)

fn la_abi_load8(data: Slice[u8], edit c: LaAbiCursor, edit s: Slice[u8]) -> u32:
	facets fuel
	let n=la_abi_var(data:, edit c:)
	if n>as_u64(s.len): return s.len+1
	for i in 0..<as_u32(n): s[i]=0
	let k=la_abi_var(data:, edit c:)
	if k>n: return s.len+1
	var at: u64=0
	for j in 0..<as_u32(k):
		at=at+la_abi_var(data:, edit c:)
		if at>=n: return s.len+1
		s[as_u32(at)]=as_u8(la_abi_var(data:, edit c:)&0xff)
		at=at+1
	return as_u32(n)

fn la_abi_digest8(a: Slice[u8]) -> u64:
	facets fuel
	var h: u64=0xcbf29ce484222325
	for i in 0..<a.len:
		h=(h^as_u64(a[i]))*%0x100000001b3
	return h

// Brings a memory slot to the state the record names; returns the slot.
fn la_abi_memory(data: Slice[u8], edit c: LaAbiCursor, edit mem: Slice[u64], edit lens: Slice[u32]) -> u32:
	facets fuel
	let k=la_abi_var(data:, edit c:)
	if k>={SLOTS} or c.at>=data.len: return {SLOTS}
	let slot=as_u32(k)
	let kind=data[c.at]
	c.at=c.at+1
	if kind==1:
		let n=la_abi_var(data:, edit c:)
		if n>{CAP} or n<as_u64(lens[slot]): return {SLOTS}
		for i in lens[slot]..<as_u32(n): mem[slot*{CAP}+i]=0
		lens[slot]=as_u32(n)
	if kind==2:
		let n=la_abi_load(data:, edit c:, edit s: mem.tail_mut(slot*{CAP}).take_mut({CAP}))
		if n>{CAP}: return {SLOTS}
		lens[slot]=n
	if kind>2: return {SLOTS}
	return slot
''']
    for index, name in enumerate(order):
        params, ret = sigs[name]
        body = [f'fn la_abi_call_{index}(data: Slice[u8], edit c: LaAbiCursor, edit mem: Slice[u64], edit lens: Slice[u32], edit w0: Slice[u64], edit w1: Slice[u64], edit v0: Slice[u8]) -> bool:\n\tfacets fuel\n']
        args = []
        wide = 0
        for p, t, edit in params:
            if t == 'm':
                body.append(f'\tlet m_{p}=la_abi_memory(data:, edit c:, edit mem:, edit lens:)\n\tif m_{p}>={SLOTS}: return false\n\tlet n_{p}=lens[m_{p}]\n')
                tail = f'mem.tail_mut(m_{p}*{CAP}).take_mut(n_{p})' if edit else f'mem.tail(m_{p}*{CAP}).take(n_{p})'
            elif t == 'w':
                buf = f'w{wide}'
                wide += 1
                body.append(f'\tlet n_{p}=la_abi_load(data:, edit c:, edit s: {buf})\n\tif n_{p}>{buf}.len: return false\n')
                tail = f'{buf}.take_mut(n_{p})' if edit else f'{buf}.take(n_{p})'
            elif t == 'b':
                body.append(f'\tlet n_{p}=la_abi_load8(data:, edit c:, edit s: v0)\n\tif n_{p}>v0.len: return false\n')
                tail = f'v0.take_mut(n_{p})' if edit else f'v0.take(n_{p})'
            elif t == 'i32':
                body.append(f'\tlet s_{p}=la_abi_i32(data:, edit c:)\n')
                tail = f's_{p}'
            else:
                conv = 'as_u32(' if t == 'u32' else '('
                body.append(f'\tlet s_{p}={conv}la_abi_var(data:, edit c:))\n')
                tail = f's_{p}'
            args.append(('edit ' if edit and t in 'mwb' else '') + f'{p}: {tail}')
        assert wide <= 2, name
        body.append(f'\tif c.at>=data.len: return false\n\tlet r={name}({", ".join(args)})\n')
        if ret == 'bool':
            body.append('\tvar got: u64=0\n\tif r: got=1\n')
        else:
            body.append(f'\tlet got=as_u64(r)\n' if ret != 'u64' else '\tlet got=r\n')
        body.append('\tif la_abi_var(data:, edit c:)!=got: return false\n')
        wide = 0
        for p, t, edit in params:
            if t == 'w':
                if edit:
                    body.append(f'\tif c.at+8>data.len or la_abi_digest(a: w{wide}.take(n_{p}))!=data.read_u64_le(c.at): return false\n\tc.at=c.at+8\n')
                wide += 1
            if t == 'b' and edit:
                body.append(f'\tif c.at+8>data.len or la_abi_digest8(a: v0.take(n_{p}))!=data.read_u64_le(c.at): return false\n\tc.at=c.at+8\n')
        for p, t, edit in params:
            if t == 'm' and edit:
                body.append(f'\tif c.at+8>data.len or la_abi_digest(a: mem.tail(m_{p}*{CAP}).take(n_{p}))!=data.read_u64_le(c.at): return false\n\tc.at=c.at+8\n')
        body.append('\treturn true\n')
        out.append(''.join(body))
    arms = ''.join(f'\t\tif f=={i}: ok=la_abi_call_{i}(data:, edit c:, edit mem: mem.as_mut_slice(), edit lens: lens.as_mut_slice(), edit w0: w0.as_mut_slice(), edit w1: w1.as_mut_slice(), edit v0: v0.as_mut_slice())\n' for i in range(len(order)))
    out.append(f'''
// Returns 0, or the number of the first call whose answer differs.
fn la_abi_replay(data: Slice[u8]) -> u32:
	facets fuel
	var mem: FixedArray[u64, {SLOTS*CAP}]=fixed_new()
	var lens: FixedArray[u32, {SLOTS}]=fixed_new()
	var w0: FixedArray[u64, {WIDE}]=fixed_new()
	var w1: FixedArray[u64, {WIDE}]=fixed_new()
	var v0: FixedArray[u8, {BYTES}]=fixed_new()
	var c=LaAbiCursor(at: 0)
	var calls: u32=0
	while c.at<data.len:
		let n=la_abi_var(data:, edit c:)
		if n==0:
			for k in 0..<{SLOTS}: lens[k]=0
			continue
		calls=calls+1
		if n>as_u64(data.len-c.at): return calls
		let end=c.at+as_u32(n)
		let f=data[c.at]
		c.at=c.at+1
		var ok=false
{arms}		if not ok or c.at!=end: return calls
	return 0
''')
    return ''.join(out), order

def chunks(data, size=16000):
    """Split a trace at chunk starts into blocks of about size bytes."""
    starts = []
    at = 0
    while at < len(data):
        n = shift = 0
        while True:
            x = data[at]
            at += 1
            n |= (x & 0x7f) << shift
            shift += 7
            if x < 0x80:
                break
        if n == 0:
            starts.append(at - 1)
        at += n
    assert at == len(data) and starts and starts[0] == 0
    blocks, begin = [], 0
    for s in starts[1:] + [len(data)]:
        if s - begin >= size or s == len(data):
            blocks.append(data[begin:s])
            begin = s
    return blocks
