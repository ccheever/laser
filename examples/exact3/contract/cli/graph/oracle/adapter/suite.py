"""Compare the full contract and consumer suites, including stock failures."""
from collections import Counter
import re
from cases import cases, env, tree, stock
from group_runner import work, run, evidence, failures


def suite(adapted):
    environment = env.copy()
    if adapted:
        environment.update(CLI_WORK=str(work), RUSTC_WRAPPER=str(stock.parent/'compiler.py'),
                           RUSTDOCFLAGS=f'-L dependency={work} --extern cli_k={work}/libcli_k.rlib')
    label = 'adapter' if adapted else 'reference'
    depth = 'stack_depth::deep_whens_fit_a_small_stack'
    isolated = run(3,label+'_depth',['cargo','test','--offline','--locked','-p','contract','--test','it',depth,'--','--exact'],
                   cwd=tree,exits=(0,101),**environment)
    isolate = evidence['rungs']['3'][-1]
    isolate['case'] = depth
    isolate['aborted'] = 'fatal runtime error: stack overflow, aborting' in isolated
    assert isolate['aborted'] or 'test '+depth+' ... ok' in isolated or 'test '+depth+' ... FAILED' in isolated
    if isolate['aborted']:
        isolate['output']='fatal runtime error: stack overflow, aborting'
    output = run(3,label,['cargo','test','--offline','--locked','--no-fail-fast',
                          '-p','contract','-p','exact-agent-mcp','--','--test-threads=2','--skip',depth],
                 cwd=tree,exits=(0,101),**environment)
    step = evidence['rungs']['3'][-1]
    if 'process didn\'t exit successfully' in output or 'error: could not compile' in output:
        failures.append(label+' incomplete suite')
    counts,bad = summarize(output, label, step)
    if isolate['aborted']:
        counts['contract']['aborted']+=1
        bad['contract '+depth]+=1
    else:
        result='ok' if isolate['exit']==0 else 'FAILED'
        counts['contract'][result]+=1
        if result=='FAILED':
            bad['contract '+depth]+=1
    return counts,bad


def summarize(output,label,step):
    group = 'contract'
    counts = {group:Counter(), 'exact-agent-mcp':Counter()}
    bad, passed = [], set()
    for line in output.splitlines():
        if line.lstrip().startswith(('Running ', 'Doc-tests ')):
            group = ('exact-agent-mcp' if 'exact_agent_mcp' in line or 'exact-agent-mcp' in line
                     else 'contract')
        if m := re.match(r'test (\S+)(?: - should panic)? \.\.\. (ok|FAILED|ignored)\b',line):
            name, result = m.groups()
            counts[group][result] += 1
            if result == 'ok':
                passed.add(name)
            if result == 'FAILED':
                bad.append(group+' '+name)
    totals = re.findall(r'^test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;', output, re.M)
    assert totals
    for i, key in enumerate(['ok','FAILED','ignored']):
        assert sum(int(row[i]) for row in totals) == sum(c[key] for c in counts.values()), key
    step.update(counts=counts, failures=sorted(bad), assigned_passed=len(cases() & passed))
    print(label, counts, 'missing', sorted(cases()-passed))
    if step['exit'] and not bad:
        failures.append(label+' failed outside tests')
    if not counts['exact-agent-mcp']['ok'] or cases()-passed:
        failures.append(label+' missing required cases')
    return counts, Counter(bad)


def compare(before, after):
    added = after[1]-before[1]
    evidence['added_failures'] = sorted(added.elements())
    for package, counts in before[0].items():
        if sum(counts.values()) != sum(after[0][package].values()):
            failures.append('test count changed in '+package)
    if added:
        failures.append('new failures in adapter suite')
