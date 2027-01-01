"""Isolated typed-field, validity and internal parameter experiments on ARM64.

@ref LLP 0068.036.003#predeclared-correctness-tests — independent traces and mutations.
"""
import argparse
import ctypes
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import platform
import random
import re
import shutil
import statistics
import subprocess
import sys
import tempfile
import time

from abi import prepare

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
MASK = (1 << 64) - 1
BAD = 4 << 32
ERROR = 1 << 63


def command(args, env=None, check=True):
    result = subprocess.run([str(a) for a in args], capture_output=True, text=True, env=env)
    if check and result.returncode:
        raise RuntimeError(f'local command failed ({result.returncode}): {result.stdout[-1200:]} {result.stderr[-1200:]}')
    return result


def build(tool, source, folder, label):
    env = dict(os.environ, LASER_CACHE=str(folder / (label + '-cache')))
    c = folder / (label + '.c')
    start = time.perf_counter_ns()
    p = command([sys.executable, '-B', tool / 'laser.py', 'build', source, '--whole', '-o', c], env)
    frontend = (time.perf_counter_ns() - start) / 1e6
    if 'checker that proves it is not built' in p.stderr:
        raise RuntimeError('unmatched proof-tool configuration')
    lib = folder / (label + '.dylib')
    start = time.perf_counter_ns()
    command(['clang', '-O3', '-mllvm', '-vectorize-slp=false', '-fno-builtin-memset', '-DNO_SLP', '-dynamiclib', '-I', tool, c, '-o', lib])
    compile_ms = (time.perf_counter_ns() - start) / 1e6
    return c, lib, dict(frontend_ms=frontend, clang_ms=compile_ms, c_bytes=c.stat().st_size, library_bytes=lib.stat().st_size)


def header(tool, source, folder, label):
    path = folder / (label + '.h')
    command([sys.executable, '-B', tool/'laser.py', 'build', source, '--whole', '-o', path],
            dict(os.environ, LASER_CACHE=str(folder/(label+'-header-cache'))))
    return path


class Native:
    def __init__(self, path):
        self.lib = ctypes.CDLL(str(path))
        self.store = ctypes.create_string_buffer(1292)
        self.address = ctypes.addressof(self.store)
        arities = {'reset':1, 'allocate':4, 'release':4, 'read_raw':4, 'read_named':4, 'read_scalar':4, 'update':5,
                   'peer_update':3, 'through_witness':5, 'known_read':1, 'opaque_edit':0, 'epoch_of':0, 'retired':0,
                   'set_epoch':1, 'digest':0, 'pair_values':1, 'nominal_only':1}
        wide = {'allocate','read_raw','read_named','read_scalar','through_witness','digest','pair_values'}
        for name, n in arities.items():
            f = getattr(self.lib, name)
            f.argtypes = [ctypes.c_void_p] + [ctypes.c_uint32] * n
            f.restype = ctypes.c_uint64 if name in wide else None if name in ('reset','set_epoch') else ctypes.c_uint32
        for name in ('mixing','mixing_scalar'):
            f = getattr(self.lib,name)
            f.argtypes, f.restype = [ctypes.c_uint32,ctypes.c_uint32], ctypes.c_uint32

    def call(self, name, *args):
        return getattr(self.lib, name)(self.address, *args)


class Model:
    def __init__(self, domain):
        self.domain, self.epoch, self.retired = domain, 1, 0
        self.cells = [[0]*5 for _ in range(64)]

    def valid(self, h, wanted):
        domain, slot, gen, kind = h
        return domain == self.domain and slot < 64 and kind == wanted and self.cells[slot][2] == wanted and self.cells[slot][1] == 1 and gen != 0 and self.cells[slot][0] == gen

    def allocate(self, kind,a,b,mode):
        if kind not in (1,2): return ERROR | 3
        if self.epoch == 0xffffffff: return ERROR | 5
        self.epoch += 1
        for i,c in enumerate(self.cells):
            if c[1] != 0: continue
            if mode == 1 and c[0] == 7:
                c[1] = 2
                self.retired += 1
                continue
            c[:] = [c[0] % 7 + 1,1,kind,a,b]
            return i << 32 | c[0]
        return ERROR | 1

    def read(self,h):
        return self.cells[h[1]][3] if self.valid(h,1) else BAD

    def release(self,h):
        if not self.valid(h,h[3]): return 4
        if self.epoch == 0xffffffff: return 5
        self.epoch += 1
        self.cells[h[1]][1] = 0
        return 0

    def update(self,h,value):
        if not self.valid(h,1): return 4
        if self.epoch == 0xffffffff: return 5
        self.epoch += 1
        self.cells[h[1]][3] = value
        return 0

    def digest(self):
        h = (self.domain + self.epoch*3 + self.retired*5) & MASK
        for cell in self.cells:
            for value in cell:
                h = (h*977 + value) & MASK
        return h


def require(ok, message):
    if not ok: raise ValueError(message)


def traces(native, seed):
    rng = random.Random(seed)
    native.call('reset',17)
    model, handles = Model(17), []
    for step in range(2000):
        choice = rng.randrange(5)
        if choice <= 1:
            kind,a,b,mode = rng.randrange(1,3),rng.getrandbits(32),rng.getrandbits(32),rng.randrange(2)
            got = native.call('allocate',kind,a,b,mode)
            require(got == model.allocate(kind,a,b,mode), 'allocation differs from value model')
            if not got & ERROR: handles.append((17,got>>32,got&0xffffffff,kind))
        else:
            h = rng.choice(handles) if handles and rng.randrange(4) else (rng.randrange(16,19),rng.randrange(70),rng.randrange(10),rng.randrange(1,3))
            if choice == 2:
                require(native.call('release',*h) == model.release(h), 'release differs')
            elif choice == 3:
                value = rng.getrandbits(32)
                require(native.call('update',*h,value) == model.update(h,value), 'update differs')
            else:
                expected = model.read(h)
                require(all(native.call(name,*h) == expected for name in ('read_raw','read_named','read_scalar')), 'read differs')
        require(native.call('digest') == model.digest(), 'state/failure cleanup differs')
    return 2000


def controls(native):
    out = {}
    native.call('reset',19)
    first = native.call('allocate',1,11,21,0)
    h = (19,first>>32,first&0xffffffff,1)
    require(native.call('read_named',*h)==11,'first read')
    epoch = native.call('epoch_of')
    require(native.call('known_read',h[1])==21 and native.call('epoch_of')==epoch,'known read changed witness')
    require(native.call('opaque_edit')==0 and native.call('through_witness',epoch,*h)==6<<32,'heap write failed to kill witness')
    require(native.call('peer_update',h[1],31,41)==31 and native.call('pair_values',h[1])==(31<<32|41),'stale copy-back')
    require(native.call('read_named',*h)==31,'alias update not in place')
    out['in_place_alias_update'] = 'passes'
    for label,bad in [('foreign',(20,*h[1:])),('outside',(19,64,h[2],1)),('zero_generation',(19,h[1],0,1)),('wrong_kind',(*h[:3],2))]:
        require(native.call('read_named',*bad)==BAD,label)
        out[label]='runtime rejection'
    out['matching_forgery'] = 'accepted: public metadata constructors are not capabilities'
    require(native.call('read_named',*tuple(h))==31,'matching metadata unexpectedly refused')
    require(native.call('release',*h)==0 and native.call('read_named',*h)==BAD,'free did not invalidate')
    out['unused_stale_handle']='no failure until access'
    for _ in range(6):
        got = native.call('allocate',1,77,88,0)
        fresh=(19,got>>32,got&0xffffffff,1)
        require(native.call('read_named',*h)==BAD,'stale key authorized before wrap')
        require(native.call('release',*fresh)==0,'wrap control release')
    got = native.call('allocate',1,99,88,0)
    require((got>>32,got&0xffffffff)==h[1:3] and native.call('read_named',*h)==99,'wrapping control did not expose ABA')
    out['wrapping_generation']='old handle aliases replacement after seven same-slot allocations'
    out['nominal_only_after_reuse']='accepted: nominal slot type is not liveness'
    require(native.call('nominal_only',h[1])==99,'nominal control')
    native.call('reset',23)
    old = None
    for i in range(449):
        got=native.call('allocate',1,i,0,1)
        if got & ERROR:
            require(i==448,'retirement ended early')
            break
        fresh=(23,got>>32,got&0xffffffff,1)
        if old is None:old=fresh
        if i:require(native.call('read_named',*old)==BAD,'retirement revived old identity')
        require(native.call('release',*fresh)==0,'retirement release')
    require(native.call('retired')==64 and native.call('read_named',*old)==BAD,'retirement control')
    out['retirement']='all 64 slots retired after 448 allocations; old identity stays invalid'
    native.call('reset',29)
    got=native.call('allocate',1,3,4,1)
    h=(29,got>>32,got&0xffffffff,1)
    native.call('set_epoch',0xffffffff)
    state=native.call('digest')
    require(native.call('update',*h,9)==5 and native.call('allocate',1,1,1,1)==ERROR|5,'epoch exhaustion')
    require(native.call('digest')==state,'exhaustion changed state')
    out['epoch_exhaustion']='failure before mutation'
    for slot in (0,1,63,0xffffffff):
        for x in (0,1,0x80000000,0xffffffff):
            require(native.lib.mixing(slot,x)==native.lib.mixing_scalar(slot,x),'wrapper arithmetic differs')
    return out


def compile_cases(tool, folder, prefix):
    common='record Ref: slot: u32\nrecord Other: slot: u32\nrecord Pair: ref: Ref, n: u32\n'
    cases={
        'wrong_nominal_type': common+'fn read(r: Ref) -> u32: return r.slot\npub fn test(x: u32) -> u32: return read(Other(slot: x))\n',
        'missing_field': common+'pub fn test(r: Ref) -> u32: return r.absent\n',
        'value_vs_slot': 'record Value: bits: u64\nrecord Slot: bits: u64\nfn use_value(v: Value) -> u64: return v.bits\npub fn test(x: u64) -> u64: return use_value(Slot(bits: x))\n',
        'later_argument_mutation': common+'fn leaf(r: Ref, x: u32) -> u32: return r.slot +% x\nfn change(edit p: Pair) -> u32:\n\tp.ref.slot +%= 1\n\treturn 0\npub fn test(edit p: Pair) -> u32: return leaf(p.ref, change(edit p))\n',
        'borrow_across_grow': 'record B: bytes: u8[+]\nfn grow(edit b: B): b.bytes.add_many(4096, 7)\npub fn test() -> u8:\n\tvar b: B\n\tb.bytes.add(1)\n\tread view = b.bytes[0..<b.bytes.len]\n\tgrow(edit b)\n\treturn view[0]\n',
        'list_header_across_grow': 'record B: bytes: u8[+]\nfn grow(edit b: B): b.bytes.add_many(4096, 7)\npub fn test() -> u8:\n\tvar b: B\n\tb.bytes.add(1)\n\tread view = b.bytes\n\tgrow(edit b)\n\treturn view[0]\n',
        'explicit_count_as_slot': common+'pub fn test(count: u32) -> u32: return Ref(slot: count).slot\n',
        'same_type_field': 'record Pair: left, right: u32\npub fn test(p: Pair) -> u32: return p.right\n',
    }
    out={}
    for name,text in cases.items():
        path=folder/(name+'.lsr');path.write_text(text)
        p=command([sys.executable,'-B',tool/'laser.py','build',path,'--whole','-o',folder/(prefix+'-'+name+'.c')],dict(os.environ,LASER_CACHE=str(folder/(prefix+'-cases-cache'))),False)
        out[name]='compile rejection' if p.returncode else 'accepted'
    return out


def abi_controls(scratch, folder):
    source = HERE/'abi_cases.lsr'
    out = {}
    for label, tool in (('normal', ROOT/'r'), ('scratch', scratch)):
        c, lib, _ = build(tool, source, folder, label+'-abi')
        text = c.read_text()
        selected = {}
        for name in ('alias_sensitive', 'callback', 'byte_leaf', 'half_leaf', 'pair_leaf', 'wide_leaf'):
            match = re.search(r'[^\n]*f_'+name+r'(?:__\w+)?\([^\n]*', text)
            require(match is not None, 'missing ABI exclusion helper')
            selected[name] = match[0]
        for name in ('alias_sensitive', 'callback', 'byte_leaf', 'half_leaf', 'pair_leaf'):
            require('*p_r' in selected[name], 'ineligible parameter ABI changed')
        require(('*p_r' in selected['wide_leaf']) == (label == 'normal'), 'wide parameter convention')
        library = ctypes.CDLL(str(lib))
        library.exclusions.argtypes, library.exclusions.restype = [ctypes.c_uint32], ctypes.c_uint64
        library.wide.argtypes, library.wide.restype = [ctypes.c_uint64]*2, ctypes.c_uint64
        answers = [library.exclusions(x) for x in (0,1,0x80000000,0xffffffff)]
        for x in (0,1,1<<63,MASK):
            for y in (0,1,1<<63,MASK):
                require(library.wide(x,y) == (((x+y)&MASK)*977)&MASK, 'wide arithmetic differs')
        h = header(tool, source, folder, label+'-abi')
        require('public_word(const Word *r)' in h.read_text(), 'public wrapper ABI changed')
        require('edit_word(Word *r' in h.read_text(), 'edit wrapper ABI changed')
        out[label] = dict(signatures=selected, boundary_answers=answers, header_sha256=hashlib.sha256(h.read_bytes()).hexdigest())
    require(out['normal']['boundary_answers'] == out['scratch']['boundary_answers'], 'excluded paths differ')
    require(out['normal']['header_sha256'] == out['scratch']['header_sha256'], 'public headers differ')
    return out


def mutations(folder):
    text = (HERE/'store.lsr').read_text()
    versions = {
        'wrong_named_field': text.replace('return s.cells[r.slot].left', 'return s.cells[r.slot].right'),
        'wrong_raw_offset': text.replace('* 20 + 12..+4', '* 20 + 16..+4'),
        'harmless_nominal_rename': text.replace('NodeRef', 'SlotRef'),
    }
    out = {}
    for name, source in versions.items():
        path = folder/(name+'.lsr');path.write_text(source)
        _, lib, _ = build(ROOT/'r', path, folder, name)
        native = Native(lib)
        try:
            controls(native)
            traces(native, 36003)
            passes = True
        except ValueError:
            passes = False
        require(passes == (name == 'harmless_nominal_rename'), 'mutation control was not distinguished')
        out[name] = 'passes' if passes else 'detected by value tests; accepted by compiler'
    return out


def interval(values):
    rng = random.Random(36003)
    medians = sorted(statistics.median(rng.choices(values,k=len(values))) for _ in range(2000))
    return dict(median_percent=statistics.median(values), lower_percent=medians[49], upper_percent=medians[1949])


def measure(folder, normal, scratch, normal_c, scratch_c):
    h = header(ROOT/'r', HERE/'store.lsr', folder, 'store')
    experimental_h = header(folder/'r', HERE/'store.lsr', folder, 'scratch-store')
    require(h.read_bytes() == experimental_h.read_bytes(), 'benchmark public ABI differs')
    executables = {}
    for label, lib in (('normal', normal), ('scratch', scratch)):
        exe = folder/(label+'-bench')
        command(['clang','-std=c11','-O3','-Wall','-Wextra','-Werror','-I',folder,HERE/'bench.c',lib,'-o',exe])
        executables[label] = exe
    # Count emitted intervals, including final alignment, without inventing a
    # count for helpers which Clang merged or removed. Public callers stay real.
    spec = importlib.util.spec_from_file_location('typed_symbol_reader', ROOT/'one/leaf/verify.py')
    reader = importlib.util.module_from_spec(spec);sys.modules[spec.name] = reader;spec.loader.exec_module(reader)
    words = {}
    prefixes = {}
    for label, c in (('normal', normal_c), ('scratch', scratch_c)):
        obj = folder/(label+'.o');command(['clang','-O3','-mllvm','-vectorize-slp=false','-fno-builtin-memset','-DNO_SLP','-c',c,'-o',obj])
        symbols = command(['nm', obj]).stdout
        words[label] = {}
        for name in ('f_raw_get','f_named_get','f_scalar_get','f_blend','f_scalar_blend','read_named','read_scalar','mixing','mixing_scalar','lookup_named','lookup_scalar'):
            if not re.search(r'\b_'+name+r'$', symbols, re.M):
                words[label][name] = dict(status='not retained or merged; no instruction count claimed')
                continue
            _, instructions, relocations = reader.symbol_image(obj,name)
            words[label][name] = dict(interval_words=len(instructions), relocation_ranges=len(relocations))
        disassembly = command(['otool','-tvV', normal if label == 'normal' else scratch]).stdout
        linked_symbols = command(['nm', normal if label == 'normal' else scratch]).stdout
        decoded = {int(m[1],16):m[2] for m in re.finditer(r'^([0-9a-f]+)\t([^\n]*)$',disassembly,re.M)}
        prefixes[label] = {}
        for name in ('f_named_get','f_blend'):
            # The linker can fold identical functions under one printed label;
            # resolve the exact symbol address instead of guessing that label.
            symbol = re.search(r'^([0-9a-f]+)\s+[tT]\s+_'+name+r'$',linked_symbols,re.M)
            require(symbol is not None, 'retained native helper missing')
            at = int(symbol[1],16)
            require(all(at+i*4 in decoded for i in range(7)), 'native helper prefix incomplete')
            prefixes[label][name] = [decoded[at+i*4] for i in range(7)]
    candidates = [('raw','normal','raw'), ('by_address','normal','named'), ('by_value','scratch','named'),
                  ('scalar','normal','scalar'), ('scalar_noise','normal','scalar')]
    workloads = dict(lookup=1000000, validated=400000, integrated=100000, mixing=1000000)
    samples, summary = {}, {}
    for work, n in workloads.items():
        arms = candidates if work != 'mixing' else candidates[1:]
        samples[work] = []
        for block in range(15):
            row = {}
            for label, binary, arm in arms if block % 2 == 0 else reversed(arms):
                answer = json.loads(command([executables[binary],work,arm,n]).stdout)
                row[label] = dict(ns_per_operation=answer['nanoseconds']/n, checksum=answer['checksum'])
            require(len({r['checksum'] for r in row.values()}) == 1, 'benchmark arm outputs differ')
            samples[work].append(row)
        summary[work] = dict(iterations=n, paired_blocks=15, arms={})
        for label,_,_ in arms:
            values = [(row[label]['ns_per_operation']/row['scalar']['ns_per_operation']-1)*100 for row in samples[work]]
            summary[work]['arms'][label] = dict(median_ns=statistics.median(row[label]['ns_per_operation'] for row in samples[work]),
                                               vs_scalar=interval(values))
        summary[work]['by_value_vs_address'] = interval([(row['by_value']['ns_per_operation']/row['by_address']['ns_per_operation']-1)*100 for row in samples[work]])
    resident = {}
    for label, exe in executables.items():
        usage = command(['/usr/bin/time','-l',exe,'integrated','named','100000'])
        matched = re.search(r'(\d+)\s+maximum resident set size',usage.stderr)
        require(matched is not None, 'native process memory measurement missing')
        resident[label] = int(matched[1])
    return dict(rule='15 alternating paired blocks; thread CPU time; one-sixteenth warmup; 2000 deterministic bootstrap median resamples; negative percent faster; intervals do not prove universal bounds',
                compiler=command(['clang','--version']).stdout.splitlines()[0], workloads=summary, raw_samples=samples,
                hardware=command(['sysctl','-n','machdep.cpu.brand_string']).stdout.strip(),
                generated_public_header_sha256=hashlib.sha256(h.read_bytes()).hexdigest(), mach_o_function_intervals=words,
                native_helper_prefixes=prefixes, process_peak_resident_bytes=resident,
                resident_caveat='One integrated process per arm; includes caller, loader, libraries and stack, not just store allocation.')


def signatures(c):
    text=c.read_text()
    out={}
    for name in ('raw_get','named_get','scalar_get','blend'):
        match=re.search(r'[^\n]*f_'+name+r'\([^\n]*',text)
        require(match is not None,'missing retained helper signature')
        out[name]=match[0]
    return out


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--measure',action='store_true')
    a=p.parse_args()
    with tempfile.TemporaryDirectory(prefix='laser-typed-') as name:
        d=Path(name);scratch=prepare(d)
        normal_c,normal_lib,normal_build=build(ROOT/'r',HERE/'store.lsr',d,'normal')
        scratch_c,scratch_lib,scratch_build=build(scratch,HERE/'store.lsr',d,'scratch')
        ordinary,experimental=Native(normal_lib),Native(scratch_lib)
        result=dict(platform=platform.platform(),python=sys.version.split()[0],base_revision=command(['git','-C',ROOT,'rev-parse','HEAD']).stdout.strip(),
                    scope='Scratch internal pure readonly wrapper parameters only; normal compiler and public ABI unchanged.',
                    build=dict(normal=normal_build,scratch=scratch_build),signatures=dict(normal=signatures(normal_c),scratch=signatures(scratch_c)))
        require('T_NodeRef *p_r' in result['signatures']['normal']['named_get'],'normal wrapper is not by address')
        require('T_NodeRef p_r' in result['signatures']['scratch']['named_get'],'scratch wrapper not by value')
        result['traces']={}
        for label,native in (('normal',ordinary),('scratch',experimental)):
            result['traces'][label]=sum(traces(native,seed) for seed in (36003,36004,36005))
            result.setdefault('controls',{})[label]=controls(native)
        result['compile_cases']={label:compile_cases(tool,d,label) for label,tool in (('normal',ROOT/'r'),('scratch',scratch))}
        require(result['compile_cases']['normal']==result['compile_cases']['scratch'],'ABI patch changed source acceptance')
        accepted = {'list_header_across_grow', 'explicit_count_as_slot', 'same_type_field'}
        require(all((x=='accepted') == (name in accepted) for name,x in result['compile_cases']['normal'].items()),'source control classification differs')
        result['abi_controls'] = abi_controls(scratch,d)
        result['mutations'] = mutations(d)
        c,lib,about=build(ROOT/'r',HERE/'buffer.lsr',d,'buffer')
        buffer=ctypes.CDLL(str(lib))
        buffer.buffer_epoch.restype=ctypes.c_uint32;buffer.existing_pool.restype=ctypes.c_uint32
        require(buffer.buffer_epoch()==4100 and buffer.existing_pool()==0,'buffer/pool controls failed')
        result['buffer_growth']=4100;result['existing_pool']='stale and foreign ids rejected'
        result['memory']=dict(store_bytes=1292,fixed_cells=64,generation_values=7,store_dynamic_allocations=0,
                              caveat='runtime/build allocations are not counted by this fixed-store figure; buffer test allocates')
        if a.measure:result['measurements']=measure(d,normal_lib,scratch_lib,normal_c,scratch_c)
        result['source_sha256']={x.name:hashlib.sha256(x.read_bytes()).hexdigest() for x in HERE.iterdir() if x.suffix in ('.lsr','.py','.c')}
        result['compiler_sha256']={str(x.relative_to(ROOT)):hashlib.sha256(x.read_bytes()).hexdigest() for x in (ROOT/'r/program.py',ROOT/'r/body.py',ROOT/'r/laser.py',ROOT/'r/rt.h',ROOT/'r/std/pool.lsr')}
        result['recommendation']='Keep existing named fields and access-time validity checks as bounded library evidence; keep ABI patch isolated pending actual paired results and separate-compilation/real-port evidence.'
        print(json.dumps(result,indent=2))


if __name__=='__main__':
    main()
