"""Run independent checks in dependency order, then link all release archives."""
import csv, json, os, shutil, subprocess, sys
from collections import Counter
from pathlib import Path
import records

root=Path.cwd()
target=Path(os.environ['CARGO_TARGET_DIR']).resolve()
work=target/'apple-joined'
work.mkdir(exist_ok=True)
mode=sys.argv[1:] or []
group_build=mode==['build']
report={'compiler':os.environ['K_PIN'],'rust_pin':os.environ['EXACT3_PIN'],'groups':{}}
libraries=[]
failed=[]

def groups():
    with (root/'GROUPS.tsv').open() as fp:
        rows=list(csv.DictReader(fp,delimiter='\t'))
    assert list(rows[0])==['group','paths','needs','ready','state']
    paths=[p for row in rows for p in row['paths'].split(',')]
    assert len(paths)==len(set(paths))==47
    report['paths']=len(paths)
    done={'-'}
    while rows:
        next_row=next((r for r in rows if set(r['needs'].split(','))<=done),None)
        if next_row is None: raise RuntimeError('dependency cycle or unknown group')
        rows.remove(next_row)
        done.add(next_row['group'])
        yield next_row['group']

def inventory():
    with (root/'GROUPS.tsv').open() as fp:
        groups=list(csv.DictReader(fp,delimiter='\t'))
    rungs=Counter()
    statuses=Counter()
    missing=[]
    for spec in groups:
        name=spec['group']
        ledger=(root if name=='lead' else root/name)/'coverage.csv'
        expected=set(spec['paths'].split(','))
        found=set()
        if ledger.exists():
            with ledger.open() as fp:
                for entry in csv.DictReader(fp):
                    path=entry['rust_path']
                    if path not in expected or path in found:
                        raise ValueError(f'{name} has an unassigned or duplicate coverage row for {path}')
                    found.add(path)
                    rungs[entry['rung']]+=1
                    statuses[entry['status']]+=1
        missing.extend(sorted(expected-found))
    return dict(recorded=sum(statuses.values()),by_status=dict(statuses),by_rung=dict(rungs),
                unreported=missing)

def archives():
    result={}
    for folder,dirs,files in os.walk(target):
        dirs[:]=[d for d in dirs if d not in {'debug','release','.git','incremental','exact','adapted','clone','mutation_source'}]
        for f in files:
            if f.endswith('.a'):
                path=Path(folder)/f
                result[path]=path.stat().st_mtime_ns
    return result

def project(name):
    # A group check may regenerate evidence. Keep each other writer's
    # checkout immutable. Mirror the path and expose sibling providers.
    clone=work/'clone'
    here=clone
    for origin,part in [(root.parents[2],'examples'),(root.parents[1],'exact3'),(root.parent,'apple'),(root,name)]:
        here.mkdir(exist_ok=True)
        for item in origin.iterdir():
            peer=here/item.name
            if item.name not in {part,'.git'} and not peer.exists() and not peer.is_symlink():
                peer.symlink_to(item,target_is_directory=item.is_dir())
        here=here/part
        if here.is_symlink(): here.unlink()
    if here.exists(): shutil.rmtree(here)
    shutil.copytree(root/name,here,symlinks=True)
    return here

def run_group(name):
    state=report['groups'][name]={}
    if name!='lead' and not (root/name).is_dir():
        state['status']='not landed'
        return
    manifest=work/(name+'.libs')
    manifest.unlink(missing_ok=True)
    env=dict(os.environ,APPLE_LIBRARIES=str(manifest))
    if name=='lead':
        args=[sys.executable,'-B','oracle/check.py',*mode]
        cwd=root
    else:
        if not (root/name/'check.sh').is_file():
            state['status']='missing check.sh'
            failed.append(name)
            return
        cwd=project(name)
        env['TMPDIR']=str(work/name)
        (work/name).mkdir(exist_ok=True)
        args=['bash','./check.sh',*(['build'] if group_build else [])]
        before=archives()
    print('Checking',name,flush=True)
    result=subprocess.run(args,cwd=cwd,env=env)
    state.update(command=' '.join(['python3',*args[1:]] if name=='lead' else args),exit=result.returncode)
    if not mode and (not result.returncode or name=='lead') and (cwd/'evidence.json').exists():
        data=json.loads((cwd/'evidence.json').read_text())
        if name in ('lead','snapshot'):
            assert data['compiler']==report['compiler'] and data['rust_pin']==report['rust_pin']
            state['verified_pin']=data['compiler']
        if name=='snapshot':
            # The lead owns this group. Its source was cloned only to keep
            # other group directories immutable during evidence generation.
            shutil.copyfile(cwd/'evidence.json',root/'snapshot/evidence.json')

    if result.returncode: failed.append(name)
    if name=='lead':
        libs=[target/'apple-check'/('lib'+item+'.a') for item in ('apple','names','admit')]
    elif manifest.exists():
        libs=[(target/path).resolve() for path in manifest.read_text().splitlines() if path]
    else:
        libs=[p for p,stamp in archives().items() if before.get(p)!=stamp]
    state['archives']=[str(p.relative_to(target)) for p in libs]
    if not libs or not all(p.is_file() for p in libs):
        state['status']='missing release archive'
        failed.append(name)
    else:
        libraries.extend(libs)
        state['status']='failed' if result.returncode else 'passed'

def link():
    # Link all objects, even those a minimal smoke call would not reference.
    main=work/'joined.c'
    main.write_text('''#include <stdint.h>
#include <stdbool.h>
extern uint32_t appleshot_apple_snapshot_presented(bool, uint32_t, bool, bool, bool *);
extern uint32_t laser_apple_links_create(bool, uint32_t *);
extern uint32_t laser_apple_accessibility(uint32_t, uint32_t *);
int main(void) {
    uint32_t r = 0;
    bool visible = false;
    if (appleshot_apple_snapshot_presented(false, 19, false, true, &visible) || !visible) return 3;
    if (appleshot_apple_snapshot_presented(false, 19, false, false, &visible) || visible) return 4;
    if (laser_apple_links_create(false, &r) || r != 1) return 1;
    return laser_apple_accessibility(r, &r) || r != 3;
}
''')
    args=['cc','-std=c11','-ffp-contract=off',str(main)]
    if sys.platform=='darwin':
        for lib in libraries: args.extend(['-Xlinker','-force_load','-Xlinker',str(lib)])
    else:
        args+=['-Wl,--whole-archive',*map(str,libraries),'-Wl,--no-whole-archive','-lm']
    args+=['-o',str(work/'joined')]
    report['link']={'command':' '.join(args).replace(str(target),'$CARGO_TARGET_DIR'),'archives':len(libraries)}
    subprocess.run(args,check=True,cwd=work)
    subprocess.run([work/'joined'],check=True,cwd=work)
    report['link']['smoke']='passed'

def main():
    if mode and mode not in (['build'],['differential']):
        return subprocess.call([sys.executable,'-B','oracle/check.py',*mode])
    for name in groups():
        try: run_group(name)
        except Exception as error:
            print(name,error,file=sys.stderr)
            report['groups'][name]['status']='check error'
            report['groups'][name]['error']=str(error).replace(str(target),'$CARGO_TARGET_DIR')
            failed.append(name)
    try:
        report['imports']=records.check(root,work/'records',os.environ['LASER'])
    except Exception as error:
        failed.append('imports')
        print(error,file=sys.stderr)
    try: link()
    except Exception as error:
        failed.append('link')
        print(error,file=sys.stderr)
    try: report['coverage']=inventory()
    except Exception as error:
        failed.append('coverage')
        print(error,file=sys.stderr)
    report['failed']=sorted(set(failed))
    dest=work/'combined-evidence.json' if mode else root/'combined-evidence.json'
    dest.write_text(json.dumps(report,indent=2)+'\n')
    print('Joined',len(libraries),'archives. Failed:',report['failed'],flush=True)
    return int(bool(failed))

if __name__=='__main__': sys.exit(main())
