#!/usr/bin/env python3
"""Summarize samply save-only profiles with address-level DWARF symbolication.
Usage: python3 summarize.py RAW_DIRECTORY OUTPUT_DIRECTORY
Only positive threadCPUDelta is counted (microseconds of thread CPU time).
Expand inline frames; self = innermost frame; inclusive = each distinct function
on a stack, once. Rows represent functions, not proved source-loop attribution.
"""
import collections
import gzip
import json
import pathlib
import sys


def category(name, file, lib):
    if 'libsystem_malloc' in lib or name.split(' ')[0] in ('_free','_malloc','_calloc','_realloc','_posix_memalign') or any(x in name for x in ['__rust_alloc', '__rust_dealloc', '__rust_realloc', '__rdl_', 'alloc::alloc::', '__rust_no_alloc', 'malloc_zone_', 'malloc_type_', 'szone_', 'nanov2_', '_xzm_']):
        return 'allocator'
    if name.startswith(('born_perf::','diet_timing::','expiring_counts::','census_', 'test::')):
        return 'fixture'
    if '/snapback4/crates/' in file and '/src/' in file:
        return 'first-party'
    if '/snapback4/crates/' in file and ('/tests/' in file or '/examples/' in file):
        return 'fixture'
    if name.startswith(('snapback4_', '<snapback4_', 'snapback4::', '<snapback4::')) and not file:
        return 'first-party-unlocated'
    if '/rustc/' in file or '/.cargo/' in file or file.startswith(('cargo:', '/rust/')) or '/rust/library/' in file or any(x in name for x in ['serde', 'sqlite3', 'core::', 'alloc::', 'std::', 'rusqlite', 'hashbrown', 'unicode_normalization']):
        return 'dependency/std'
    if name.startswith('0x'):
        return 'unresolved'
    return 'system/other'


def shortpath(file):
    prefix = '/Users/ccheever/projects/laser-lanes/_src/snapback4/'
    return file.removeprefix(prefix)


def analyze(profile_path, output):
    p = json.load(gzip.open(profile_path))
    exact = {(li, addr): info for li,addr,info in json.load(gzip.open(str(profile_path).replace('.json.gz','.addresses.json.gz')))}
    totals = collections.Counter()
    own = collections.Counter()
    inclusive = collections.Counter()
    locations = collections.Counter()
    stacks = collections.Counter()
    observed = 0
    window = None
    runlog = profile_path.with_name(profile_path.name.replace('.json.gz','.run.log'))
    if runlog.exists():
        for line in runlog.read_text().splitlines():
            if line.startswith('CENSUS_WINDOW '):
                window=json.loads(line.removeprefix('CENSUS_WINDOW '))
    cache = {}
    for t in p['threads']:
        def frame(fi):
            key = (t['tid'], fi)
            if key in cache:
                return cache[key]
            ft, funcs, resources = t['frameTable'], t['funcTable'], t['resourceTable']
            fu = ft['func'][fi]
            resource = funcs['resource'][fu]
            libid = resources['lib'][resource] if resource is not None and resource >= 0 else None
            lib = p['libs'][libid]['debugName'] if libid is not None else ''
            addr = ft['address'][fi]
            info = exact.get((libid,addr), {})
            if info.get('function'):
                # API inlines are innermost first; symbol is the outer frame.
                frames = [info] + list(reversed(info.get('inlines',[])))
                result = [(f['function'], f.get('file',''), f.get('line'), lib) for f in frames]
            else:
                result = [(t['stringArray'][funcs['name'][fu]], '', None, lib)]
            cache[key] = result
            return result
        st = t['stackTable']
        stack_cache = {}
        def stack(si):
            if si is None:
                return ()
            if si not in stack_cache:
                parent = st['prefix'][si]
                stack_cache[si] = stack(parent) + tuple(frame(st['frame'][si]))
            return stack_cache[si]
        for si, delta, when in zip(t['samples']['stack'], t['samples']['threadCPUDelta'], t['samples']['time']):
            if window and not window['start_unix_ms'] <= p['meta']['startTime']+when <= window['end_unix_ms']:
                continue
            if not delta or si is None:
                continue
            frames = stack(si)
            if not frames:
                continue
            observed += 1
            stacks[frames] += delta
            leaf = frames[-1]
            cat = category(leaf[0], leaf[1], leaf[3])
            totals[cat] += delta
            own[(cat, leaf[0])] += delta
            locations[(cat, shortpath(leaf[1]), leaf[2], leaf[0])] += delta
            for cat_name in set((category(f[0], f[1], f[3]), f[0]) for f in frames):
                inclusive[cat_name] += delta
    total = sum(totals.values())
    name = profile_path.name.removesuffix('.json.gz')
    result = {'name':name,'cpu_us':total,'positive_cpu_samples':observed,'categories_us':dict(totals),'window':window}
    lines = [f'# {name}', '', '[observed] samply CPU-weighted profile, inline frames expanded.',
             f'Positive-CPU samples: {observed}; sampled thread CPU: {total/1e6:.6f} s.',
             'Percentages use ALL sampled thread CPU (including fixture, dependencies and allocator).',
             'Self = innermost inline frame; inclusive = distinct function occurrence per stack.',
             'Inclusive rows overlap; they must not be added. CPU deltas are attributed to the current sampled stack.', '', '## Exclusive categories', '']
    for cat, us in totals.most_common():
        lines.append(f'{100*us/total:7.3f}% {us/1000:10.3f} ms  {cat}')
    for cat in ['first-party','first-party-unlocated','dependency/std','allocator','fixture','system/other','unresolved']:
        lines += ['', f'## {cat}: top functions by self CPU', '', 'self % | inclusive % | function', '---: | ---: | ---']
        for (c, fn), us in own.most_common():
            if c == cat and us:
                lines.append(f'{100*us/total:.3f} | {100*inclusive[(c,fn)]/total:.3f} | `{fn}`')
                if sum(1 for l in lines[lines.index(f'## {cat}: top functions by self CPU')+1:] if ' | `' in l) >= 25:
                    break
        lines += ['', f'## {cat}: top functions by inclusive CPU', '', 'inclusive % | self % | function', '---: | ---: | ---']
        count = 0
        for (c, fn), us in inclusive.most_common():
            if c == cat and us:
                lines.append(f'{100*us/total:.3f} | {100*own[(c,fn)]/total:.3f} | `{fn}`')
                count += 1
                if count >= 25:
                    break
    lines += ['', '## First-party self CPU source locations (top 50)', '', 'self % | source | function', '---: | --- | ---']
    for (cat, file, line, fn), us in [r for r in locations.most_common() if r[0][0]=='first-party'][:50]:
        lines.append(f'{100*us/total:.3f} | {file}:{line} | `{fn}`')
    output.mkdir(parents=True, exist_ok=True)
    (output/(name+'.md')).write_text('\n'.join(lines)+'\n')
    (output/(name+'.metrics.json')).write_text(json.dumps(result,indent=2)+'\n')
    # Complete function and source data; permits inspection below the printed top 25.
    with (output/(name+'.functions.tsv')).open('w') as f:
        f.write('category\tself_us\tinclusive_us\tfunction\n')
        for c, fn in sorted(set(own)|set(inclusive)):
            f.write(f'{c}\t{own[(c,fn)]}\t{inclusive[(c,fn)]}\t{fn}\n')
    # Resolved full stacks stay beside raw profiles, not in git.
    with gzip.open(profile_path.parent/(name+'.stacks.json.gz'),'wt') as f:
        json.dump([[us, frames] for frames,us in stacks.items()],f)
    print(json.dumps(result))


if __name__ == '__main__':
    raw, output = map(pathlib.Path,sys.argv[1:])
    for profile in sorted(raw.glob('*.json.gz')):
        if not any(x in profile.name for x in ['.stacks.', '.addresses.']):
            analyze(profile,output)
