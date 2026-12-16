"""Run independent checks in dependency order, then link all release archives."""
import csv, json, os, shutil, subprocess, sys
from collections import Counter
from pathlib import Path
import group_stage, baseline, records, seams, storage, session_providers

root=Path.cwd()
target=Path(os.environ['CARGO_TARGET_DIR']).resolve()
work=target/'apple-joined'
work.mkdir(exist_ok=True)
mode=sys.argv[1:] or []
group_build=mode==['build']
report={'provider_pins':group_stage.pins,'compiler':os.environ['K_PIN'],'rust_pin':os.environ['EXACT3_PIN'],'groups':{}}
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
    lines=Counter()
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
                    if not group_build:
                        count=len((Path(os.environ['RUST_TREE'])/path).read_bytes().splitlines())
                        if count!=int(entry['rust_lines']): raise ValueError(f'{path}: Rust line count changed')
                    lines[entry['rung']]+=int(entry['rust_lines'])
                    rungs[entry['rung']]+=1
                    statuses[entry['status']]+=1
        missing.extend(sorted(expected-found))
    if missing: failed.append('coverage')
    return dict(recorded=sum(statuses.values()),by_status=dict(statuses),by_rung=dict(rungs),
                rust_lines_by_rung=dict(lines),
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

def run_group(name):
    state=report['groups'][name]={}
    if name!='lead' and not (root/name).is_dir():
        state['status']='not landed'
        if group_build: failed.append(name)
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
        cwd=group_stage.project(root,work,name)
        # A copied report from another machine is never evidence of this run.
        if not mode: (cwd/'evidence.json').unlink(missing_ok=True)
        if name in ('text','canvas') and not mode:
            import sample_driver
            state['sample_driver']=sample_driver.stage(cwd)
        if name=='gestures' and not group_build:
            # Extend the isolated replay before fingerprinting. Keep the
            # group's own tests, Rust vectors and K implementation intact.
            guards=(root/'oracle/gesture_boundaries.lsrk').read_text()
            # The group splits off per-file cases at section markers.
            # The common Wasm driver calls the lead export on every run.
            boundary=cwd/'oracle/boundary.lsrk'
            boundary.write_bytes(guards.encode()+b'\n'+boundary.read_bytes())
            with (cwd/'oracle/wasm.mjs').open('a') as f:
                f.write((root/'oracle/gesture_memory.mjs').read_text())
            state['lead_boundaries']=guards.count('pub fn test_gesture_')
            state['lead_wasm_controls']=['normal append','allocation failure and retry',
                                        'cue allocation failure','commit row allocation failure']
            state['mutation_source']=seams.gesture_sample(cwd)
            env.setdefault('GESTURE_MUTATION_JOBS','2')
            # The wrapper supplies laser_motion via --extern outside Cargo's
            # dependency graph. Refresh its direct consumer on a warm run.
            base=target/'apple-gestures'
            if (base/'integrated/Cargo.toml').is_file() and (base/'native-target').is_dir():
                import fcntl
                with (base/'suite.lock').open('a') as lock:
                    fcntl.flock(lock,fcntl.LOCK_EX)
                    subprocess.run(['cargo','clean','--offline','--locked','--target-dir',
                                    base/'native-target','-p','exact-motion'],cwd=base/'integrated',check=True)
                state['refreshed_native_dependency']='exact-motion'
        if name=='gestures' and not group_build and sys.platform=='darwin':
            # ld64.lld cannot parse the installed SDK's arm64e.x1 targets.
            env['CCC_OVERRIDE_OPTIONS']='x-fuse-ld=lld'
            state['test_linker']='Apple ld via CCC_OVERRIDE_OPTIONS=x-fuse-ld=lld'
        env['TMPDIR']=str(work/name)
        (work/name).mkdir(exist_ok=True)
        args=['bash','./check.sh',*(['build'] if group_build else [])]
        if group_build and name in ('gestures','snapshot','text','canvas'):
            args=[sys.executable,'-B',root/'oracle/fleet.py',name]
        if not group_build: before=archives()
    receipt=cwd/'evidence.json'
    previous=receipt.stat().st_mtime_ns if receipt.exists() else None
    print('Checking',name,flush=True)
    result=subprocess.run(args,cwd=cwd,env=env)
    state.update(command=' '.join(map(str,args)).replace(str(root),'$APPLE').replace(sys.executable,'python3'),
                 exit=result.returncode)
    if not mode:
        if not receipt.is_file() or previous==receipt.stat().st_mtime_ns:
            raise RuntimeError(f'{name} did not publish a fresh report')
        data=json.loads(receipt.read_text())
        compiler=data.get('compiler_pin') if name=='gestures' else data.get('compiler')
        assert compiler==report['compiler'] and data['rust_pin']==report['rust_pin'], name
        state['verified_pin']=compiler
        if name=='gestures':
            # Preserve the other lane's ledger and report. Capture our own
            # observations, including a failed unfiltered suite.
            replay=data.get('rung2',{})
            state['build']=data.get('rung1')
            state['replay']={k:replay.get(k) for k in ('vectors','native','wasm32','adapted_rows','skip_adapter','generated')}
            state['mutations']={k:len(rows)-1 for k,rows in replay.get('mutations',{}).items()}
            state['mutation_provenance']=replay.get('mutation_provenance',{})
            state['shared']=data.get('shared',{})
            state['failures']=data.get('failures',[])
            expected=state['mutation_source']
            assert set(state['mutations'])==set(expected['files']).union(expected['group_runner'])
            state['nonrefused']=[]
            for stem, count in state['mutations'].items():
                meta=state['mutation_provenance'][stem]
                assert meta['pin']==report['compiler']
                assert count==meta['limit']==expected['limit'] and meta['seed']==expected['seed']
                state['nonrefused'].extend(row for row in replay['mutations'][stem][1:] if row.split('\t')[5]!='refused')
            if state['nonrefused']: failed.append(name)
            state['integration']=data.get('rung3')
        elif name!='lead':
            # Staffing changes must neither drop an adapter nor edit its owner's checkout.
            shutil.copyfile(cwd/'evidence.json',work/name/'evidence.json')
            state['observations']={key:data[key] for key in (
                'vectors','wasm','native','lean','bypass','bypasses','seeds','generated',
                'controller','differential','rung3') if key in data}
            fields={
                'snapshot':('branches','adapter_calls','replace','fallback','controls','faults','mutations',
                            'stock_full','adapted_full','grid_bits','extent_bits','observations','offset_documents'),
                'canvas':('full_lean','extended','worker_traces','pump_traces','entry_controls',
                          'owner_controls','mutations','integration'),
                'text':('wire','portable','ascii','bucket_guards','owners','negative_controls','integrated',
                        'tier','link','ascii_observations','cache_observations','styled_vectors','generated_owners',
                        'generated_cache','generated_styled','generated_records','cargo_binding_trace',
                        'recorded_mutation_samples')
            }
            for key in fields.get(name,()):
                state['observations'][key]=data[key]

    if result.returncode: failed.append(name)
    if name=='lead':
        libs=[target/path for path in group_stage.archive_paths(report['compiler'])['lead']]
    elif manifest.exists():
        libs=[(target/path).resolve() for path in manifest.read_text().splitlines() if path]
    elif group_build:
        raise RuntimeError(f'{name} did not publish its archive manifest')
    else:
        libs=[p for p,stamp in archives().items() if before.get(p)!=stamp]
    state['archives']=[str(p.relative_to(target)) for p in libs]
    if not libs or not all(p.is_file() and p.stat().st_size for p in libs):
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
    if not group_build:
        subprocess.run([work/'joined'],check=True,cwd=work)
        report['link']['smoke']='passed'

def compiler_identity():
    # A coordinated rollout can replace the installed executable during a
    # long Cargo build. Do not publish a mixed run under the original pin.
    version=subprocess.check_output([os.environ['LASER'],'--version'],text=True).strip()
    if 'git='+report['compiler'] not in version.split():
        raise RuntimeError(f"compiler changed since sourcing the environment: {version}")
    return version

def main():
    if mode and mode not in (['build'],['differential']):
        return subprocess.call([sys.executable,'-B','oracle/check.py',*mode])
    if group_build:
        # An early provider rejection never reaches fleet.build's reset.
        # Invalidate the previous delivery before checking any group.
        for output in ('combined-evidence.json','joined','fleet/libjoined.a','fleet/joined.wasm'):
            (work/output).unlink(missing_ok=True)
    report["compiler_identity"]=compiler_identity()
    if group_build:
        # A current manifest must never certify an earlier build's archive.
        for paths in group_stage.archive_paths(report['compiler']).values():
            for path in paths: (target/path).unlink(missing_ok=True)
    for name in groups():
        try: run_group(name)
        except Exception as error:
            print(name,error,file=sys.stderr)
            report['groups'][name]['status']='check error'
            report['groups'][name]['error']=str(error).replace(str(target),'$CARGO_TARGET_DIR')
            failed.append(name)
    if group_build or not mode:
        # A group can build successfully and later fail its stock Cargo
        # suite. Check the joined K independently of those test results.
        import fleet
        try:
            group_stage.check_archives(report['groups'],report['compiler'])
            if group_build and failed:
                raise RuntimeError('group build failed')
            report['fleet']=fleet.build(root,work,libraries)
        except Exception as error:
            report['fleet_error']=str(error).replace(str(target),'$CARGO_TARGET_DIR')
            print('Joined K build:',error,file=sys.stderr)
            failed.append('fleet')
    if not group_build:
        for key,check in [('imports',lambda: records.check(root,work/'records',os.environ['LASER'])),
                          ('shared',seams.check)]:
            try: report[key]=check()
            except Exception as error:
                print(key,repr(error),file=sys.stderr)
                failed.append(key)
    # A rejected provider would otherwise produce a second, misleading
    # undefined-symbol failure from linking an incomplete set of archives.
    if not group_build or 'fleet' in report:
        try: link()
        except Exception as error:
            failed.append('link')
            print(error,file=sys.stderr)
    if not mode and (root/'gestures/oracle/suite.py').is_file():
        dest=work/'native/evidence.json'
        dest.unlink(missing_ok=True)
        result=subprocess.run([sys.executable,'-B','oracle/joint.py'],cwd=root)
        if dest.is_file(): report['native']=json.loads(dest.read_text())
        if result.returncode or not dest.is_file(): failed.append('native')
    try: report['coverage']=inventory()
    except Exception as error:
        failed.append('coverage')
        print(error,file=sys.stderr)
    if compiler_identity()!=report['compiler_identity']:
        raise RuntimeError('compiler changed during the Apple run')
    report['failed']=sorted(set(failed))
    status=int(bool(failed)) if mode else baseline.classify(report,root)
    dest=work/'combined-evidence.json' if mode else root/'combined-evidence.json'
    dest.write_text(json.dumps(report,indent=2)+'\n')
    if group_build and status:
        print('Joined build failed:', report['failed'],flush=True)
    else:
        print('Joined',len(libraries),'archives. Failed:',report['failed'],flush=True)
    if not mode: print('Comparison:', report['comparison'],flush=True)
    return status

if __name__=='__main__': sys.exit(main())
