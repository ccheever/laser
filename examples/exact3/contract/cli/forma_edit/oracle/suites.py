from stage import *
import re, json
cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p','contract','-p','exact-agent-mcp','--','--test-threads=2']
def environment():
    temp=work.parent.parent/'forma-fixtures'
    temp.mkdir(exist_ok=True)
    return dict(os.environ,CARGO_TARGET_DIR=str(tree/'target'),TMPDIR=str(temp),FE_LIB=str(work),RUST_MIN_STACK='16777216',CARGO_PROFILE_TEST_DEBUG='0')
def summary(data):
    tests=re.findall(r'^test (\S+) \.\.\. (ok|FAILED|ignored)',data,re.M)
    failed=sorted(name for name,status in tests if status=='FAILED')
    targets=re.findall(r'^error: test failed, to rerun pass `(.*?)`',data,re.M)
    messages=[line.replace(str(tree),'$TREE')[:420] for line in data.splitlines() if 'overflowed its stack' in line or 'fatal runtime error' in line or 'instructions exceed' in line or 'format_slate failed' in line]
    dependent=[]
    for section in data.split('     Running ')[1:]:
        if '/exact-agent-mcp/' in section.splitlines()[0]:
            dependent.extend(re.findall(r'^test (\S+) \.\.\. ok$',section,re.M))
    # Keep failure excerpts, including hashes and first assertion lines.
    lines=data.splitlines()
    for i,line in enumerate(lines):
        if line.startswith("thread '") and 'panicked at' in line:
            messages.extend(x.replace(str(tree),'$TREE')[:240] for x in lines[i:i+4])
    return dict(dependent_passes=sorted(dependent),passed=sum(status=='ok' for _,status in tests),failed=len(failed),ignored=sum(status=='ignored' for _,status in tests),failures=failed,failed_targets=targets,output=messages)
def execute(label,args=cmd):
    print('suite',label,flush=True)
    p=work/(label+'.log')
    with p.open('w') as f: r=subprocess.run(args,cwd=tree,env=environment(),stdout=f,stderr=subprocess.STDOUT)
    data=p.read_text(errors='replace')
    report=summary(data)
    report.update(command=' '.join(args),exit=r.returncode)
    if r.returncode and not report['failed_targets']:report['output'].append(data[-1400:].replace(str(work),'$WORK'))
    print(label,r.returncode,report['passed'],report['failed'],report['failed_targets'],flush=True)
    return report
forms=['cargo','test','--offline','--locked','-p','contract','--test','it','--','forma_','--test-threads=2']
def stock():
    stage()
    return execute('stock')
def adapted(reference):
    broad=execute('adapt_forms',forms)
    current=execute('adapted')
    from collections import Counter
    def statuses(name):
        return Counter(re.findall(r'^test (\S+) \.\.\. (ok|FAILED|ignored)',(work/(name+'.log')).read_text(errors='replace'),re.M))
    return dict(named_status_multisets_equal=statuses('stock')==statuses('adapted'),stock=reference,adapted=current,forma=broad,
                added_failures=sorted(set(current['failures'])-set(reference['failures'])),
                missing_failures=sorted(set(reference['failures'])-set(current['failures'])),
                new_forma_failures=sorted(set(broad['failures'])-set(reference['failures'])))
if __name__=='__main__':
    import install
    before=stock()
    install.install()
    result=adapted(before)
    (work/'integration.json').write_text(json.dumps(result,indent=2)+'\\n')
    raise SystemExit(any(result[k]['exit'] for k in ['stock','adapted','forma']))

def named(data):
    from collections import Counter
    return Counter(re.findall(r'^test (\S+) \.\.\. (ok|FAILED|ignored)',data,re.M))

def statuses(label):
    return named((work/(label+'.log')).read_text(errors='replace'))

def comparison(before,after):
    def changes(delta):
        return sorted([name,status,n] for (name,status),n in delta.items())
    return dict(named_status_multisets_equal=bool(before) and before==after,
                removed=changes(before-after),added=changes(after-before))

def compare_logs(reference,current):
    return comparison(statuses(reference),statuses(current))

def check_suite(evidence,label,report,delta=None,baseline=None):
    # A Cargo failure without a corresponding test or target is an
    # infrastructure failure. A different roster is a discrepancy too.
    failures=evidence.setdefault('failed_steps',[])
    known=evidence.setdefault('baseline_failures',[])
    if delta is not None:
        report['comparison']=delta
    if not report['passed']+report['failed']+report['ignored']:
        failures.append(label+' has no test results')
    elif delta is not None and not delta['named_status_multisets_equal']:
        failures.append(label+' named statuses differ')
    elif baseline is not None and (report['exit'],sorted(report['failed_targets']))!=(baseline['exit'],sorted(baseline['failed_targets'])):
        failures.append(label+' exit or failed targets differ')
    elif report['exit']:
        if report['exit']==101 and report['failed_targets']:
            known.append(label)
            if baseline is not None and delta is not None:
                evidence.setdefault('matched_baselines',[]).append(label)
            elif label not in ('stock','stock_forms'):
                evidence.setdefault('unpaired_failures',[]).append(label)
        else:
            failures.append(label+' runner failed')
    elif report['failed']:
        failures.append(label+' inconsistent result')

def exit_code(evidence):
    # Baseline failures are still recorded, and never establish rung 3.
    # Only a completed comparison can excuse a nonzero suite status.
    if evidence['failed_steps']:return 1
    if evidence.get('unpaired_failures') or (evidence.get('baseline_failures') and not evidence.get('matched_baselines')):return 2
    return 0

def check_classifier():
    ok='test forma_rows_check::a_worst_case_write_is_checked_within_the_budget ... ok\n'
    red=ok.replace(' ok',' FAILED')+'error: test failed, to rerun pass `-p contract --test it`\n'
    for old,new,expected in [(ok,ok,0),(red,red,0),(ok,red,1),(red,ok,1),(ok,'',1),(ok,ok+ok,1)]:
        ev={}
        check_suite(ev,'fixture',dict(summary(new),exit=101 if new==red else 0),comparison(named(old),named(new)),dict(summary(old),exit=101 if old==red else 0))
        assert exit_code(ev)==expected,ev

    for code,targets in [(101,[]),(1,['-p contract --test it']),(101,['other'])]:
        ev={}
        check_suite(ev,'wrong failure',dict(summary(red),exit=code,failed_targets=targets),
                    comparison(named(red),named(red)),dict(summary(red),exit=101))
        assert exit_code(ev)==1
    ev={}
    check_suite(ev,'unpaired',dict(summary(red),exit=101))
    assert exit_code(ev)==2
