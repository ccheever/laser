#!/usr/bin/env python3
"""Untrusted, table-free layer-four ablations on the proved tuned image.

@ref LLP 0002.003#34-producers — proposals are checked against literal words.
@ref LLP 0002.003#36-benchmark-discipline — development files and goldens only.
"""
import argparse
import importlib.util
import json
import re
import shutil
import statistics
import sys
from pathlib import Path

PACKAGE = Path(__file__).resolve().parent
ROOT = PACKAGE.parent
RAW = PACKAGE / 'raw/shape'
PIN = '1d99836c6885d4f59027925249aef8bcc1be303cf5ce0aaba5c8294d80d5428b'


def configure():
    spec = importlib.util.spec_from_file_location('tune_screen', ROOT/'validator-tune/screen.py')
    tune = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(tune)
    tune.RAW = RAW
    common = tune.configure()
    import parity
    import parity_recipes
    parity.RAW = RAW
    parity_recipes.route_results = lambda code, fs: tune.route_results(code, fs, common)
    def bind(name):
        m, _, _ = common.instrument.load_generated(name)
        data = common.instrument.object_text(RAW/(name+'-count-source.o'))
        assert len(data) == 24420
        assert data[24108:] == (RAW/'tuned.bin').read_bytes()[24108:]
        assert data[4*m['codeWords']:24108] == bytes(24108-4*m['codeWords'])
        (RAW/(name+'.bin')).write_bytes(data)
        common.write(name+'-image.json', dict(codeWords=m['codeWords'],words=6105,
            imageSha256=common.digest(RAW/(name+'.bin')),poolBytes=309,paddingBytes=3))
    common.bind_image = bind
    # This checkout lacks historical benchmark executables. Build our own driver.
    def build(names):
        (RAW/'bins').mkdir(exist_ok=True)
        for name in names:
            common.bind_image(name)
            common.instrument.count_image(name)
            for variant in (name,name+'-count'):
                common.shape.build_binary(variant,25904)
                common.run(['clang','-c',RAW/(variant+'.s'),'-o',RAW/(variant+'-linked.o')],variant+'-linked')
                common.bind_binary(variant)
        common.stamp('M0 BUILD '+', '.join(names))
    common.build = build
    return common,tune


def prepare(common,inputs_only=False):
    (RAW/'bins').mkdir(parents=True,exist_ok=True)
    base = ROOT/'validator-tune/raw/tune'
    assert common.digest(base/'tuned.bin') == PIN
    for suffix in ('.s','.json','.bin','-image.json'):
        shutil.copy2(base/('tuned'+suffix), RAW/('tuned'+suffix))
    if not inputs_only:
        common.stamp('START date -u: 2026-10-29T19:19:11Z; stop 2026-10-30T03:19:11Z')


def fixed_emit(common, source, name, m, original, fs, changes):
    common.image.emit(m,original,fs,name,changes)
    path = RAW/(name+'.s')
    text = path.read_text()
    # Preserve source ABI extent and canonical pool placement, including for
    # insertions: reconstruct the non-code zero gap after the new code.
    for i in range(m['codeWords'],len(m['words'])-78):
        text = text.replace(f'L{4*i:x}:\n.long {m["words"][i]}\n','')
    code = text.split('_experiment_code_end:\n')[0]
    words = sum(bool(s) and not s.endswith(':') and not s.startswith('.') for s in code.splitlines())
    assert words <= 6027
    text = text.replace('_experiment_code_end:\n',f'_experiment_code_end:\n.space {4*(6027-words)}, 0\n')
    path.write_text(text)
    common.write(name+'.json',common.metadata(source))
    return words


def transform(common,tune,source,name,step):
    import gap_recipes
    import parity_cache
    import parity_recipes as recipes
    import v2promo_alloc
    m, original, fs = common.load(source)
    code = dict(original)
    stats = {}
    frames = {f['name']:f for f in common.metadata(source)['frames']}
    if step == 'caller':
        changes,stats = v2promo_alloc.allocate(code,fs,frames)
    elif step in ('cache','state'):
        state = set()
        if step == 'state':
            import v2promo
            v2promo.v2retune.frames = lambda: frames
            stats['resolved'] = v2promo.inline_state_addresses(code,fs)
            state = {h['offset'] for h in frames['lex_spans']['homes'] if h['name'].startswith('s@')}
            state |= {h['offset'] for h in frames['scan_line']['homes'] if h['indirect']}
        changes = {pc:[t] for pc,t in code.items()}
        for f in fs:
            data = frames[f['name']]
            descriptors = set(range(data['frame']+8*len(data['homes']),min(data['results'] or data['temporaries']),8))
            # Cache immutable descriptors without instance-specific state aliases.
            rewritten,allocation = parity_cache.cache_function(code,f,descriptors | state)
            changes.update(rewritten)
            stats[f['name']] = allocation
    else:
        if step == 'schedule': stats[step] = tune.schedule(code,fs,common)
        elif step == 'newline': stats[step] = newline(code,fs,common)
        elif step == 'ranges': stats[step] = boolean_ranges(code,fs,common)
        elif step == 'dispatch': stats[step] = dispatch(code,fs,common)
        elif step == 'shape':
            stats['dispatch'] = dispatch(code,fs,common)
            stats['newline'] = newline(code,fs,common)
        elif step == 'cleanup':
            for _ in range(6):
                n = gap_recipes.route(code,fs)+tune.route_results(code,fs,common)+common.optimize.dead(code)
                if not n: break
        else: raise ValueError(step)
        changes = {pc:[t] if t else [] for pc,t in code.items() if t != original[pc]}
    words = fixed_emit(common,source,name,m,original,fs,changes)
    common.write(name+'-steps.json',stats)
    if step == 'shape':
        points = [0]
        for t in code.values(): points.append(points[-1]+bool(t))
        common.write(name+'-map.json',dict(points=points,widths=[bool(t) for t in code.values()]))
    print(name,words,'words; statistics in',name+'-steps.json',flush=True)


def newline(code,fs,common):
    start,end = 0x130,0x16c
    expected = ['cmp x13, x9','cset x3, lo','cmp x13, x9',f'b.hs 0x{start+44:x}',
        'ldr x1, [x6, #0x4ca0]','ldrb w3, [x1, x13]','cmp x3, #0xa',
        'cset x0, eq','mov x1, #0x1','eor x3, x0, x1',f'b 0x{start+44:x}',
        f'cbz x3, 0x{end:x}','add x0, x13, #0x1','mov x13, x0',f'b 0x{start:x}']
    assert [code[p] for p in range(start,end,4)] == expected
    live,_ = common.optimize.liveness(code)
    assert not ({0,1,2,3,4,32} & live[end]),live[end]
    replacement = ['cmp x13, x9',f'b.hs 0x{end:x}','ldr x1, [x6, #0x4ca0]',
        'ldrb w0, [x1, x13]','cmp x0, #10',f'b.eq 0x{end:x}',
        'add x13, x13, #1',f'b 0x{start:x}']
    for p in range(start,end,4): code[p] = replacement[(p-start)//4] if p < start+32 else ''
    return dict(start=start,end=end,removed=7)


def boolean_ranges(code,fs,common):
    """Fuse scalar interval diamonds directly on the tuned Boolean CFG."""
    live,_ = common.optimize.liveness(code)
    sites = []
    for p in list(code):
        first = re.fullmatch(r'cmp x(\d+), #(0x[0-9a-f]+|\d+)',code[p])
        result = re.fullmatch(r'cset x(\d+), hs',code.get(p+4,''))
        if not first or not result: continue
        src,low,dst = int(first[1]),int(first[2],0),int(result[1])
        q = p+8
        if code.get(q) == code[p]: q += 4
        branch = re.fullmatch(r'b.lo 0x([0-9a-f]+)',code.get(q,''))
        if not branch: continue
        done = int(branch[1],16)
        upper = re.fullmatch(r'cmp x'+str(src)+r', #(0x[0-9a-f]+|\d+)',code.get(q+4,''))
        if not upper or code.get(q+8) != f'cset x{dst}, ls': continue
        if q+12 != done and not (q+16 == done and code.get(q+12) == f'b 0x{done:x}'): continue
        high = int(upper[1],0)
        if not low <= high or 32 in live[done]: continue
        if any(p < common.image.target(pc,t) < done for pc,t in code.items()
            if not p <= pc < done and common.image.mnemonic(t) != 'adr' and common.image.target(pc,t) is not None): continue
        # The result register is written on both source paths; no extra scratch.
        replacement = [f'sub x{dst}, x{src}, #{low}',f'cmp x{dst}, #{high-low}',f'cset x{dst}, ls']
        sites.append(dict(start=p,end=done,src=src,dst=dst,low=low,high=high))
        for pc in range(p,done,4): code[pc] = replacement[(pc-p)//4] if pc < p+12 else ''
    return sites


def dispatch(code,fs,common):
    """Replace whole table-free letter/word CFGs, keeping their load guards."""
    specs = [(0x3488,0x34c0,12,0,'initial'),(0x34f8,0x3554,4,0,'word'),
             (0x1cd0,0x1d2c,12,0,'word'),(0x3d78,0x3dfc,4,7,'word')]
    live,_ = common.optimize.liveness(code)
    sites = []
    for start,end,src,dst,kind in specs:
        assert code[start].startswith(('mov x0, #0x41','cmp x12, #0x41','cmp x4, #0x41'))
        assert 32 not in live[end], (start,live[end])
        occupied = live[start] | live[end] | {src,dst,6,18,29,30}
        tmp = next(r for r in [17,16,8,7,5,3,2,1] if r not in occupied)
        assert not any(start < common.image.target(p,t) < end for p,t in code.items()
            if not start <= p < end and common.image.mnemonic(t) != 'adr' and common.image.target(p,t) is not None)
        body = [f'orr x{tmp}, x{src}, #32',f'sub x{tmp}, x{tmp}, #97',
                f'cmp x{tmp}, #25',f'cset x{dst}, ls']
        if kind == 'word':
            body += [f'sub x{tmp}, x{src}, #48',f'cmp x{tmp}, #9',f'cset x{tmp}, ls',f'orr x{dst}, x{dst}, x{tmp}']
        body += [f'cmp x{src}, #95',f'cset x{tmp}, eq',f'orr x{dst}, x{dst}, x{tmp}']
        for p in range(start,end,4): code[p] = body[(p-start)//4] if p < start+4*len(body) else ''
        sites.append(dict(start=start,end=end,src=src,dst=dst,tmp=tmp,kind=kind))
    return sites


def summary(common,label):
    result = []
    for session in (1,2):
        rows = [json.loads(s) for s in (RAW/f'{label}-{session}.jsonl').read_text().splitlines()]
        groups = {}
        for row in rows:
            assert not row['official'] and 'error' not in row
            assert (row['bytes_consumed'],row['tokens'],row['refusals']) == (1451061,259741,0)
            common.checked(Path(row['binary']).name)
            groups.setdefault(Path(row['binary']).name,[]).append(row['ns_median']/1e6)
        assert all(len(xs) == 9 for xs in groups.values())
        times = {n:statistics.median(xs) for n,xs in groups.items()}
        result.append(dict(session=session,rows=len(rows),times={n:dict(ms=t,overC=t/times['arm-c'],savedC=(times['tuned']-t)/times['arm-c']) for n,t in times.items()}))
    common.write(label+'-results.json',result)
    for name in result[0]['times']:
        print(name,*[f"{r['times'][name]['ms']:.5f} ms {r['times'][name]['overC']:.4f}x saved {r['times'][name]['savedC']:.4f}" for r in result])


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('action',choices=['prepare','transform','build','verify','count','bench','summary','dump','hoist'])
    p.add_argument('names',nargs='*')
    p.add_argument('--session',type=int,choices=[1,2],default=1)
    p.add_argument('--label',default='timing')
    p.add_argument('--inputs-only',action='store_true')
    a = p.parse_args()
    common,tune = configure()
    if a.action == 'prepare': prepare(common,a.inputs_only)
    elif a.action == 'transform': transform(common,tune,*a.names)
    elif a.action == 'verify':
        import hashlib
        label = 'verify-'+hashlib.sha256(' '.join(a.names).encode()).hexdigest()[:12]
        original_run = common.run
        common.run = lambda args,tag: original_run(args,label+'-'+tag)
        tune.verify(common,a.names)
    elif a.action == 'summary': summary(common,a.label)
    elif a.action == 'hoist':
        import parity_schedule
        source,name = a.names
        shutil.copy2(RAW/(source+'.s'),RAW/('gap-'+source+'.s'))
        frames = {f['name']:f for f in common.metadata(source)['frames']}
        parity_schedule.hoist(source,name,frames=frames)
        m,code,fs = common.instrument.load_generated('gap-'+name)
        fixed_emit(common,source,name,m,code,fs,{})
    elif a.action == 'dump':
        for name in a.names:
            m,code,fs = common.load(name)
            (RAW/(name+'.dis')).write_text('\n'.join(f'{p:04x} {t}' for p,t in code.items())+'\n')
            print(name,len(code),'instructions',len(fs),'functions')
    elif a.action == 'bench':
        out = RAW/f'{a.label}-{a.session}.jsonl'
        assert not out.exists()
        names = a.names if a.session == 1 else a.names[::-1]
        common.run(['node',ROOT/'showcase/lexer/bench/run.mjs',*[common.checked(n) for n in names],
            '--input',common.CAT,'--rounds',9,'--iters',50,'--warmup',5,'--unofficial','--out',out],f'{a.label}-{a.session}')
        common.stamp(f'M0 {a.label} SESSION {a.session}')
    elif a.action == 'build' and a.inputs_only:
        for name in a.names: common.bind_image(name)
    else: getattr(common,a.action)(a.names)


if __name__ == '__main__': main()
