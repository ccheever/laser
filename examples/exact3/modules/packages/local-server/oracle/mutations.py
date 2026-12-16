# Slice the joined source by call graph for kMutation runs. Include every
# committed vector and private trace that reaches the file under test.
def slice_program(program,filename):
    chunks=re.split(r'(?m)(?=^(?:@export_abi|(?:pub )?fn |const ))',program)
    items={}
    for c in chunks:
        decl=re.match(r'^(?:(?:pub )?fn |const )(\w+)',c)
        if decl:
            items[decl[1]]=c.rstrip()+'\n'
    names=set(items)
    affected=set(re.findall(r'^(?:pub )?fn (\w+)',(root/filename).read_text(),re.M))
    calls={name:set(re.findall(r'\b\w+\b',body))&names for name,body in items.items()}
    def reach(top):
        seen=set()
        todo=list(top)
        while todo:
            x=todo.pop()
            if x not in seen:
                seen.add(x)
                todo.extend(calls[x]-seen)
        return seen
    tests={n for n in names if n.startswith('test_ls_') and reach([n])&affected}
    assert tests,filename
    keep=reach(tests)
    assert affected<=keep,('no vector calls',sorted(affected-keep))
    return '\n'.join(body for name,body in items.items() if name in keep)

def wasm(program):
    (work/'run.lsrk').write_text(program)
    if not shutil.which('wasm-ld'):
        ld=next(Path(run('rustc','--print','sysroot').strip()).glob('lib/rustlib/*/bin/gcc-ld/wasm-ld'))
        link=work/('wasm-ld-'+run('clang','-dumpversion').split('.')[0])
        link.unlink(missing_ok=True)
        link.symlink_to(ld)
        env['PATH']=str(work)+os.pathsep+env['PATH']
    log=run(laser,'build','run.lsrk','--target=wasm32','--release','--lean','-o','run.wasm')
    count=int(run('node',root/'oracle/wasm.cjs'))
    assert count==program.count('pub fn test_') and count
    return count

def scan(names,collect=False):
    import csv
    def key(row):
        return tuple(row[x] for x in ('file','line','was','became','source'))
    with (root/'mutation-survivors.tsv').open() as f:
        equivalents={key(r) for r in csv.DictReader(f,delimiter='\t') if r['reason'].strip() and r['file'] in names}
    reports={}
    compiler=hashlib.sha256(Path(laser).read_bytes()).hexdigest()
    joined=program((root/'oracle/vectors.txt').read_text())
    for file in names:
        report=work/(file+'.tsv')
        size='40' if file in ('wake.lsrk','ffi.lsrk') else '5'
        selected=slice_program(joined,file)
        identity=hashlib.sha256((env['K_PIN']+compiler+size+selected+Path(root/'oracle/mutations.py').read_text()+(root/'oracle/wasm.cjs').read_text()).encode()).hexdigest()
        stamp=report.with_suffix('.sha256')
        cmd='./check.sh probe '+file
        args=['kmutate',file,'--root','.','--seed','1','--max',size,'--jobs','1','--timeout','1200','--fast',cmd,'--run','./check.sh probe','--out',str(report)]
        commands.append(' '.join(args).replace(str(work),'$WORK'))
        if not collect:
            report.unlink(missing_ok=True)
            stamp.unlink(missing_ok=True)
            print('sampling',file,flush=True)
            status=subprocess.run(args,cwd=root).returncode
            assert status in (0,1),status
            stamp.write_text(identity)
        assert stamp.read_text()==identity,'rerun scan '+file
        with report.open() as f:
            rows=list(csv.DictReader(f,delimiter='\t'))
        lines=(root/file).read_text().splitlines()
        assert rows and all(row['file']==file and row['source']==lines[int(row['line'])-1].strip() for row in rows),file
        other=[r for r in rows if r['result']!='refused']
        for row in other:
            assert row['result']=='SURVIVED' and key(row) in equivalents,row
            equivalents.remove(key(row))
        if not collect and not other:
            assert status==0,file
        reports[file]={'program_sha256':hashlib.sha256(selected.encode()).hexdigest(),'seeded':len(rows),'equivalent':len(other),'refused':sum(row['result']=='refused' for row in rows)}
    assert not equivalents,equivalents
    return reports


def sample_all(files):
    from concurrent.futures import ThreadPoolExecutor
    # Bound independent processes on shared builders. Start the longest
    # two first, and still finish the other reports if one file fails.
    order=sorted(files,key=lambda f:f not in ('wake.lsrk','ffi.lsrk'))
    with ThreadPoolExecutor(max_workers=2) as pool:
        jobs=[pool.submit(scan,[name]) for name in order]
        for job in jobs:
            print(job.result(),flush=True)

def write_samples(files):
    import csv
    with (work/'mutations.tsv').open('w') as output:
        writer=csv.DictWriter(output,fieldnames='file line class was became result source'.split(),
                              delimiter='\t',lineterminator='\n',extrasaction='ignore',
                              quoting=csv.QUOTE_NONE,quotechar=None)
        writer.writeheader()
        for name in files:
            with (work/(name+'.tsv')).open() as f:
                writer.writerows(csv.DictReader(f,delimiter='\t'))
