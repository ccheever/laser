"""Frozen runtime pilot: prepare every artifact, then run with no compilation.

@ref LLP 0068.037.000#what-to-measure — paired evidence, noise and explicit selection.
"""
import argparse
from bisect import bisect_right
import ctypes
import hashlib
import importlib.util
import json
import math
import os
from pathlib import Path
import platform
import random
import re
import shutil
import statistics
import subprocess
import sys

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
PERF = HERE/'perf'
BASE = '1afd6f87a0488a0246097288595000ec3242b6ff'
SCANNER = 'c0258b422f8b4ef67110aa6635c41e588cf042dd7854a62b95d271d714196485'
RUST = ['rustc','--edition','2024','-C','opt-level=3','-C','codegen-units=1','-C','lto=fat','-C','panic=abort','--crate-type','cdylib','-A','warnings']
WORK = [('scan','short',40000),('scan','long_absent',40000),('scan','boundaries',25000),
        ('reader','posts',16),('reader','prose',16),('reader','small',80000),
        ('reader','invalid_control',500000),('reader','invalid_escape',500000),('reader','invalid_tail',50000)]


def command(args, env=None):
    p=subprocess.run([str(x) for x in args],capture_output=True,text=True,env=env)
    if p.returncode:raise RuntimeError(f'command failed ({p.returncode}): {p.stdout[-1000:]} {p.stderr[-2000:]}')
    return p


def digest(path):return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def module(name,path):
    spec=importlib.util.spec_from_file_location(name,path);m=importlib.util.module_from_spec(spec);sys.modules[name]=m;spec.loader.exec_module(m);return m


def freeze(dest):
    dest.mkdir(parents=True,exist_ok=True)
    names=command(['git','-C',ROOT,'ls-tree','-r','--name-only',BASE,'one/json/std']).stdout.splitlines()
    hashes={}
    for name in names:
        if not name.endswith('.lsr'):continue
        text=command(['git','-C',ROOT,'show',BASE+':'+name]).stdout
        file=dest/Path(name).name;file.write_text(text);hashes[file.name]=digest(file)
    probe='\n// Measurement edge only; incumbent search body is unchanged.\npub fn probe(text: u8[], start: u32) -> u32:\n\tif start > text.len: return text.len\n\treturn plain_end(text, start)\n'
    file=dest/'json.lsr';file.write_text(file.read_text()+probe)
    return hashes


def native(path):
    symbols=command(['nm','-nm',path]).stdout
    names={m[2]:int(m[1],16) for m in re.finditer(r'^([0-9a-f]+)\s+\(__TEXT,__text\)\s+.*?\s+(_\S+)$',symbols,re.M)}
    starts=sorted(set(names.values()))
    decoded={int(m[1],16):m[2] for m in re.finditer(r'^([0-9a-f]+)\t([^\n]*)$',command(['otool','-tvV',path]).stdout,re.M)}
    if not decoded:raise ValueError('no native text decoded')
    end=max(decoded)+4
    def body(at):
        i=bisect_right(starts,at);limit=starts[i] if i<len(starts) else end
        return [(address,text) for address,text in decoded.items() if at<=address<limit]
    found=set();pending=[names['_probe']] if '_probe' in names else []
    while pending:
        at=pending.pop()
        if at in found:continue
        found.add(at)
        if len(found)>64:raise ValueError('probe call graph exceeds bounded inspection')
        for _,text in body(at):
            m=re.match(r'(?:b|bl)\t([^ ;]+)',text)
            if not m:continue
            operand=m[1];target=names.get(operand)
            if target is None and operand.startswith('0x'):
                number=int(operand,16);i=bisect_right(starts,number)-1
                if i>=0 and number in decoded:target=starts[i]
            if target is not None and target!=at:pending.append(target)
    code=[text for at in found for _,text in body(at)]
    vectors=sum(bool(re.match(r'cmeq(?:\.16b\tv|\tv\d+\.16b)',text)) for text in code)
    wanted={}
    for name in ('_probe','_json_parse','_json_end','_f_plain_end','_f_scanner_find','_loop_scanner_find'):
        if name in names:wanted[name]=dict(interval_words=len(body(names[name])))
    return dict(symbols=wanted,probe_reachable_functions=len(found),probe_search_vector_compares=vectors,
                probe_call_graph=sorted({name for name,address in names.items() if address in found}),
                caveat='B/BL call/tail graph and symbol intervals, not instruction-equivalence proof; intervals may contain alignment and exclude conditional cold branches.')


def laser(source,out,label):
    lib=out/(label+'.dylib');c=out/(label+'.c')
    env=dict(os.environ,LASER_CACHE=str(out/(label+'-cache')),LASER_BLOCKS=str(out/(label+'-blocks')))
    p=command([sys.executable,'-B',ROOT/'r/laser.py','build',source,'-o',lib,'-o',c],env)
    text=c.read_text();artifact=native(lib)
    helper=bool(re.search(r'\bloop_(?:scanner_)?find\s*\(',text))
    diagnostics=p.stdout+'\n'+p.stderr
    fallback=bool(re.search(r'(?:find|scanner).*plain loop ships|plain loop ships.*(?:find|scanner)|checker.*not built',diagnostics))
    selected='manual' if label in ('manual','incumbent') else 'scalar'
    if label in ('checked16','checked32'):
        selected=label if helper and not fallback and artifact['probe_search_vector_compares']>=2 else 'fallback_or_unknown'
    return dict(file=lib.name,c_file=c.name,sha256=digest(lib),c_sha256=digest(c),bytes=lib.stat().st_size,
                selected=selected,checked_helper_in_C=helper,fallback_diagnostic=fallback,
                build_stdout=p.stdout,build_stderr=p.stderr,native=artifact,source_sha256={p.name:digest(p) for p in source.parent.glob('*.lsr')})


def instrument_c(out,label):
    target=out/(label+'-memory.dylib')
    command(['clang','-O3','-fno-stack-protector','-fPIC','-fvisibility=default','-shared','-include',PERF/'pay_alloc.h',out/(label+'.c'),'-o',target])
    return target.name


def rust_reader(out,name):
    dest=out/(name+'-src');shutil.copytree(ROOT/'one/json'/name,dest)
    target=out/(name+'.dylib');command([*RUST,dest/'lib.rs','-o',target])
    sources={p.name:digest(p) for p in dest.glob('*.rs')}
    shutil.copy2(PERF/'pay_alloc.rs',dest/'pay_alloc.rs')
    file=dest/'lib.rs';file.write_text(file.read_text()+'\nmod pay_alloc;\n')
    memory=out/(name+'-memory.dylib');command([*RUST,dest/'lib.rs','-o',memory])
    return dict(file=target.name,sha256=digest(target),bytes=target.stat().st_size,source_sha256=sources,memory_file=memory.name,selected='ordinary_product_context')


def prepare(out):
    out.mkdir(parents=True,exist_ok=True)
    if (out/'prepared.json').exists():raise ValueError('prepare requires fresh artifacts')
    if digest(HERE/'scanner.lsr')!=SCANNER:raise ValueError('scanner changed after validation')
    variants=module('pay_variants',HERE/'variants.py');corpus=module('pay_corpus',PERF/'corpus.py')
    manifest=dict(base_revision=BASE,scanner_sha256=SCANNER,platform=platform.platform(),hardware=command(['sysctl','-n','machdep.cpu.brand_string']).stdout.strip(),
                  clang=command(['clang','--version']).stdout.splitlines()[0],rustc=command(['rustc','--version','--verbose']).stdout,
                  laser_flags='ordinary build -o NAME.dylib -o NAME.c; default -O3 -fno-stack-protector; no --whole',
                  rust_flags=RUST,corpus=corpus.generate(out/'inputs'),arms={})
    manifest['frozen_sources']=freeze(out/'incumbent-src')
    for label in ('incumbent','manual','scalar','checked16','checked32'):
        if label=='incumbent':source=out/'incumbent-src/json.lsr'
        else:
            source=variants.generate(out/(label+'-src'),label)
            if label!='manual' and digest(source.parent/'scanner.lsr')!=SCANNER:
                # A checked source appends its block; compare the scalar prefix.
                prefix=(source.parent/'scanner.lsr').read_text().split('fast find ')[0].rstrip()+'\n'
                if hashlib.sha256(prefix.encode()).hexdigest()!=SCANNER:raise ValueError('generated scanner prefix differs')
        info=laser(source,out,label)
        info['memory_file']=instrument_c(out,label)
        manifest['arms'][label]=info
    if manifest['arms']['manual']['source_sha256']!=manifest['arms']['incumbent']['source_sha256']:
        raise ValueError('manual source differs from the pinned incumbent plus the identical public edge')
    shutil.copytree(out/'incumbent-src',out/'duplicate-src')
    duplicate=laser(out/'duplicate-src/json.lsr',out,'duplicate')
    duplicate.update(selected='duplicate_incumbent',independent_build=True,cache='duplicate-cache')
    manifest['arms']['duplicate']=duplicate
    for name in ('rust','rust_tuned'):manifest['arms'][name]=rust_reader(out,name)
    for label,extra in (('rust_scalar',[]),('rust_vector',['--cfg','vector'])):
        target=out/(label+'.dylib');command([*RUST,*extra,PERF/'scan.rs','-o',target])
        manifest['arms'][label]=dict(file=target.name,sha256=digest(target),bytes=target.stat().st_size,source_sha256=digest(PERF/'scan.rs'),native=native(target),selected='ordinary_'+label)
    manifest['harness_sha256']={p.name:digest(p) for p in [Path(__file__),*PERF.glob('*.c'),*PERF.glob('*.h'),*PERF.glob('*.rs'),PERF/'corpus.py',PERF/'PLAN.md']}
    if digest(HERE/'scanner.lsr')!=SCANNER:raise ValueError('scanner changed while preparing')
    (out/'prepared.json').write_text(json.dumps(manifest,indent=2)+'\n')
    return refresh(out)


def refresh(out):
    """Refresh only harness/inspection, preserving the prepared component binaries."""
    manifest=json.loads((out/'prepared.json').read_text())
    if manifest['arms']['manual']['source_sha256']!=manifest['arms']['incumbent']['source_sha256']:
        raise ValueError('manual source no longer matches pinned source')
    if not manifest['arms']['duplicate'].get('independent_build'):
        dest=out/'duplicate-src'
        if dest.exists() or (out/'duplicate-cache').exists():raise ValueError('independent duplicate requires fresh source and cache')
        shutil.copytree(out/'incumbent-src',dest)
        duplicate=laser(dest/'json.lsr',out,'duplicate')
        duplicate.update(selected='duplicate_incumbent',independent_build=True,cache='duplicate-cache')
        manifest['arms']['duplicate']=duplicate
    reader=module('pay_reader_paths',HERE/'reader.py')
    for label,info in manifest['arms'].items():
        if digest(out/info['file'])!=info['sha256']:raise ValueError('component binary changed')
        if label not in ('rust','rust_tuned'):info['native']=native(out/info['file'])
        if label in ('checked16','checked32'):
            text=(out/info['c_file']).read_text();width=32 if label=='checked32' else 16
            info['generated_width_matches']=f'top0: while (end0 - i >= {width})' in text and f'i = end1 - {width}' in text
            info['linked_paths']=reader.paths(out/info['file'],dict(os.environ))
            info['linked_paths_library_sha256']=info['sha256']
            admitted=info['checked_helper_in_C'] and not info['fallback_diagnostic'] and info['generated_width_matches'] and all(info['linked_paths'].values()) and info['native']['probe_search_vector_compares']>=2
            info['selected']=label if admitted else 'fallback_or_unknown'
            if not admitted:raise ValueError(f'{label}: checked width or linked scanner/reader path mismatch')
        if 'c_file' in info:
            text=(out/info['c_file']).read_text()
            if not re.search(r'DOOR\(probe\)\([^\n]*size_t n_text',text):raise ValueError('Laser probe length ABI changed')
            if not re.search(r'DOOR\(json_parse\)\([^\n]*size_t n_text',text):raise ValueError('Laser reader length ABI changed')
            info['length_ABI']='size_t'
        else:info['length_ABI']='u32'
        if label in ('rust_scalar','rust_vector') and 'memory_file' not in info:
            folder=out/(label+'-memory-src');folder.mkdir(exist_ok=True)
            shutil.copy2(PERF/'pay_alloc.rs',folder/'pay_alloc.rs')
            (folder/'lib.rs').write_text((PERF/'scan.rs').read_text()+'\nmod pay_alloc;\n')
            target=out/(label+'-memory.dylib')
            command([*RUST,*(['--cfg','vector'] if label=='rust_vector' else []),folder/'lib.rs','-o',target])
            info['memory_file']=target.name
    for name in ('clock','memory'):command(['clang','-std=c11','-O3','-Wall','-Wextra','-Werror',PERF/(name+'.c'),'-o',out/name])
    manifest['harness_sha256']={p.name:digest(p) for p in [Path(__file__),*PERF.glob('*.c'),*PERF.glob('*.h'),*PERF.glob('*.rs'),PERF/'corpus.py',PERF/'PLAN.md']}
    manifest['ABI_check']='Distinct size_t Laser and u32 Rust lengths; no call through incompatible width prototypes.'
    manifest['timer_sha256']=digest(out/'clock');manifest['memory_driver_sha256']=digest(out/'memory')
    (out/'prepared.json').write_text(json.dumps(manifest,indent=2)+'\n')
    return manifest


def preflight(out,manifest):
    """Use the true prototypes for independent scanner and product-context checks."""
    results={};rng=random.Random(370001)
    cases=[(bytes(rng.randrange(256) for _ in range(rng.randrange(300))),None) for _ in range(1000)]
    cases=[(data,rng.randrange(len(data)+1)) for data,_ in cases]
    for label,info in manifest['arms'].items():
        lib=ctypes.CDLL(str(out/info['file']));length=ctypes.c_uint32 if label.startswith('rust') else ctypes.c_size_t
        if label not in ('rust','rust_tuned'):
            f=lib.probe;f.argtypes=[ctypes.c_void_p,length,ctypes.c_uint32];f.restype=ctypes.c_uint32
            for data,start in cases:
                room=ctypes.create_string_buffer(data)
                expected=next((i for i in range(start,len(data)) if data[i] in (34,92) or data[i]<32),len(data))
                if f(room,len(data),start)!=expected or room.raw[:len(data)]!=data:raise ValueError('independent scanner preflight')
            results[label]=dict(scanner_random_cases=len(cases))
        if label in ('rust_scalar','rust_vector'):continue
        for name,args,result in [('json_parse',[ctypes.c_void_p,ctypes.c_void_p,length],ctypes.c_uint32),
                                 ('json_root',[ctypes.c_void_p],ctypes.c_uint32),
                                 ('json_write',[ctypes.c_void_p,ctypes.c_uint32,ctypes.c_void_p],ctypes.c_uint32),
                                 ('json_copy',[ctypes.c_void_p,ctypes.c_void_p,length],ctypes.c_uint32),
                                 ('json_end',[ctypes.c_void_p],None),('json_end_out',[ctypes.c_void_p],None)]:
            f=getattr(lib,name);f.argtypes=args;f.restype=result
        for name in ('posts','prose','small','invalid_control','invalid_escape','invalid_tail'):
            data=(out/'inputs/texts'/name).read_bytes();room=ctypes.create_string_buffer(data)
            doc=ctypes.create_string_buffer(256);target=ctypes.create_string_buffer(256)
            bad=lib.json_parse(doc,room,len(data))!=0
            if bad!=name.startswith('invalid'):raise ValueError('reader preflight classification')
            if not bad:
                n=lib.json_write(doc,lib.json_root(doc),target);dest=ctypes.create_string_buffer(n+1)
                if lib.json_copy(target,dest,n)!=n or json.loads(dest.raw[:n])!=json.loads(data):raise ValueError('reader preflight value')
            lib.json_end(doc);lib.json_end_out(target)
            if doc.raw!=bytes(256) or target.raw!=bytes(256) or room.raw[:len(data)]!=data:raise ValueError('reader preflight cleanup/input')
        results.setdefault(label,{})['reader_cases']=6
    (out/'preflight.json').write_text(json.dumps(results,indent=2)+'\n')
    return results


def quantile(values,p):
    values=sorted(values);at=(len(values)-1)*p;i=int(at);return values[i]+(values[min(i+1,len(values)-1)]-values[i])*(at-i)


def estimate(values):
    rng=random.Random(370001)
    boot=[statistics.median(rng.choices(values,k=len(values))) for _ in range(10000)]
    return dict(median=statistics.median(values),lower95=quantile(boot,.025),upper95=quantile(boot,.975))


def summarize(raw):
    summary={}
    for mode,work,_ in WORK:
        rows=[row for row in raw if row['mode']==mode and row['workload']==work]
        by={}
        for row in rows:by.setdefault(row['arm'],{})[row['block']]=row
        if not by:continue
        incumbent=by['incumbent'];manual=by.get('manual',incumbent);copy=by['duplicate']
        if any(len(row)!=41 for row in by.values()):raise ValueError('incomplete paired blocks')
        control=[copy[i]['nanoseconds']/incumbent[i]['nanoseconds'] for i in range(41)]
        margin=max(.03,quantile([abs(r-1) for r in control],.95))
        result=dict(primary=not work.startswith('invalid'),noise_margin=margin,noise_ratio=estimate(control),arms={})
        for label,blocks in by.items():
            values=[(blocks[i]['nanoseconds']/blocks[i]['calls'])/(manual[i]['nanoseconds']/manual[i]['calls']) for i in range(41)]
            interval=estimate(values)
            result['arms'][label]=dict(ns_per_call=statistics.median(row['nanoseconds']/row['calls'] for row in blocks.values()),ratio_vs_manual=interval,beats_margin=interval['upper95']<1-margin)
            if 'scalar' in by:
                result['arms'][label]['ratio_vs_scalar']=estimate([(blocks[i]['nanoseconds']/blocks[i]['calls'])/(by['scalar'][i]['nanoseconds']/by['scalar'][i]['calls']) for i in range(41)])
        if 'checked16' in by and 'scalar' in by:
            result['checked16_vs_scalar']=result['arms']['checked16']['ratio_vs_scalar']
        summary[mode+'/'+work]=result
    contender=[row['arms']['checked16']['beats_margin'] for row in summary.values() if row['primary'] and 'checked16' in row['arms']]
    return dict(workloads=summary,checked16_runtime_adoption=len(contender)==6 and all(contender),rule='Every one of six mandatory primaries versus manual; upper95 below 1−max(3%,duplicate p95 absolute deviation). Ordinary Rust full readers product context only.')


def selftest():
    rows=[]
    for i in range(41):
        scalar=80 if i%2==0 else 160
        for label,n in [('incumbent',100+i),('duplicate',100+i),('manual',100+i),('scalar',scalar),('checked16',scalar*9//8)]:
            rows.append(dict(mode='scan',workload='short',arm=label,block=i,nanoseconds=n,calls=1))
    result=summarize(rows)['workloads']['scan/short']['checked16_vs_scalar']
    if result!=dict(median=1.125,lower95=1.125,upper95=1.125):raise ValueError('paired scalar interval regression')
    return dict(direct_checked16_scalar=result,status='passes correlated paired synthetic control')


def baseline(out):
    manifest=json.loads((out/'prepared.json').read_text())
    if 'ABI_check' not in manifest or digest(out/'clock')!=manifest['timer_sha256']:raise ValueError('baseline timer ABI unconfirmed')
    raw=[]
    for mode,work,repetitions in WORK:
        path=out/'inputs'/('scan_'+work) if mode=='scan' else out/'inputs/texts'/work
        args=[out/'clock',mode,path,int(work.startswith('invalid')),41,repetitions]
        for label in ('incumbent','duplicate'):args += [label,'laser',out/manifest['arms'][label]['file']]
        for line in command(args).stdout.splitlines():
            row=json.loads(line);row.update(mode=mode,workload=work);raw.append(row)
        (out/'baseline-corrected-pairs.jsonl').write_text(''.join(json.dumps(row,separators=(',',':'))+'\n' for row in raw))
    result=summarize(raw);result['record_status']='Corrected size_t Laser calls; earlier u32-pointer pilot discarded.'
    result['manifest_sha256']=digest(out/'prepared.json');result['raw_pairs']='baseline-corrected-pairs.jsonl'
    (out/'baseline-corrected.json').write_text(json.dumps(result,indent=2)+'\n');return result


def run(out,validated):
    if not validated:raise ValueError('validated scalar contract, reader semantics and linked paths must be confirmed before timing')
    manifest=json.loads((out/'prepared.json').read_text())
    if 'ABI_check' not in manifest or digest(out/'clock')!=manifest['timer_sha256']:raise ValueError('timer ABI or artifact not confirmed')
    if digest(HERE/'scanner.lsr')!=SCANNER:raise ValueError('validated scanner changed')
    for label,info in manifest['arms'].items():
        if digest(out/info['file'])!=info['sha256']:raise ValueError('prepared artifact changed')
    if manifest['arms']['checked16']['selected']!='checked16':raise ValueError('checked16 fallback or unknown body: no candidate timing')
    preflight(out,manifest)
    selected=['incumbent','duplicate','manual','scalar','checked16']
    excluded=[]
    if manifest['arms']['checked32']['selected']=='checked32':selected.append('checked32')
    else:excluded.append('checked32: fallback or unknown selected body')
    raw=[]
    # No subprocess in this phase compiles, regenerates or changes an artifact.
    for mode,work,repetitions in WORK:
        labels=selected+(['rust_scalar','rust_vector'] if mode=='scan' else ['rust','rust_tuned'])
        path=out/'inputs'/('scan_'+work) if mode=='scan' else out/'inputs/texts'/work
        args=[out/'clock',mode,path,int(work.startswith('invalid')),41,repetitions]
        for label in labels:args += [label,'rust' if label.startswith('rust') else 'laser',out/manifest['arms'][label]['file']]
        p=command(args)
        for line in p.stdout.splitlines():row=json.loads(line);row.update(mode=mode,workload=work);raw.append(row)
        (out/'pairs.jsonl').write_text(''.join(json.dumps(row,separators=(',',':'))+'\n' for row in raw))
    result=summarize(raw);result['excluded']=excluded;result['manifest_sha256']=digest(out/'prepared.json')
    result['raw_pairs']='pairs.jsonl';(out/'runtime.json').write_text(json.dumps(result,indent=2)+'\n')
    return result


def memory(out):
    manifest=json.loads((out/'prepared.json').read_text());raw=[]
    plain=out/'plain_scan';plain.write_bytes(b'a'*4096)
    for label,info in manifest['arms'].items():
        if label=='duplicate' or info.get('selected')=='fallback_or_unknown':continue
        modes=[('scan','plain_scan')] if label.startswith('rust_') and label not in ('rust_tuned',) else [('scan','plain_scan'),*[( 'reader',name) for name in ('posts','prose','small')]]
        if label in ('rust','rust_tuned'):modes=[('reader',name) for name in ('posts','prose','small')]
        for mode,work in modes:
            path=plain if mode=='scan' else out/'inputs/texts'/work
            for kind,file in [('ordinary',info['file']),*([('instrumented',info['memory_file'])] if 'memory_file' in info else [])]:
                for trial in range(5):
                    answer=json.loads(command([out/'memory',out/file,path,mode,int(kind=='instrumented'),'rust' if label.startswith('rust') else 'laser']).stdout)
                    if mode=='scan' and answer['answer']!=4096:raise ValueError('memory scanner answer')
                    if mode=='reader' and answer['answer']!=0:raise ValueError('memory reader answer')
                    raw.append(dict(arm=label,kind=kind,mode=mode,workload=work,trial=trial,**answer))
    (out/'memory.jsonl').write_text(''.join(json.dumps(row,separators=(',',':'))+'\n' for row in raw))
    return dict(samples=len(raw),caveat='Ordinary process footprints and malloc-zone retained deltas include runtime/cache effects. Separate generated-C/global-Rust allocator counters count native allocation requests, may inhibit allocator optimizations, and are never timed. Laser thread piece caches remain after Doc cleanup; live_after_end is retained cache, not automatically a leak.')


def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('action',choices=['prepare','refresh','baseline','run','memory','summarize','selftest']);p.add_argument('directory',type=Path);p.add_argument('--validated',action='store_true');a=p.parse_args();out=a.directory.resolve()
    if a.action=='prepare':answer=prepare(out)
    elif a.action=='refresh':answer=refresh(out)
    elif a.action=='baseline':answer=baseline(out)
    elif a.action=='run':answer=run(out,a.validated)
    elif a.action=='memory':answer=memory(out)
    elif a.action=='selftest':answer=selftest()
    else:answer=summarize([json.loads(row) for row in (out/'pairs.jsonl').read_text().splitlines()])
    print(json.dumps(answer,indent=2))


if __name__=='__main__':main()
