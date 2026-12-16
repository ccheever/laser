"""Stage a single native replay before the existing per-seed tests."""

def grid_first_mismatch(laser, path, clean, changed):
    """Return true only for a wrong reply to a previously passing witness."""
    import hashlib
    import re
    import subprocess
    body = path.read_text()
    assert body.startswith(changed)
    suffix = body[len(changed):]
    tests = re.findall(r'^pub fn (test_gd_\w+)\(\) -> (bool|u32):', body, re.M)
    assert tests, path
    entry = '\npub fn gd_fixed_probe() -> u32:\n\tfacets fuel\n'
    for i, (name, kind) in enumerate(tests, 1):
        wrong = f'not {name}()' if kind == 'bool' else f'{name}()!=0'
        entry += f'\tif {wrong}: return {i}\n'
    entry += '\treturn 0\n'
    probe = path.with_suffix('.quick.lsrk')

    def execute(code):
        probe.write_text(code.replace('@export_abi\n', '').replace('pub fn test_gd_', 'fn test_gd_'))
        try:
            result = subprocess.run([laser,'run',probe,'--entry','gd_fixed_probe'],
                                    capture_output=True, text=True, timeout=120)
        except subprocess.TimeoutExpired:
            return None
        answer = result.stdout.strip()
        if result.returncode or not answer.isdecimal() or int(answer) > len(tests):
            return None
        return int(answer)

    original = clean+suffix+entry
    passed = getattr(grid_first_mismatch, 'passed', set())
    digest = hashlib.sha256(original.encode()).digest()
    if digest not in passed:
        if execute(original) != 0:
            # Keep the whole check for unsupported quick entries or timeouts.
            return False
        passed.add(digest)
        grid_first_mismatch.passed = passed
    mismatch = execute(body+entry)
    if mismatch:
        print('First differing fixed case', tests[mismatch-1][0], flush=True)
    return bool(mismatch)


def install(script, name):
    """Only change the staged runner. Retain its original arm checks on a miss."""
    import inspect
    import re
    code = script.read_text()
    source, changed = 'src', 'prod.replace(old,new)'
    action = 'rejected.append(row)\n            continue'
    if name == 'tracks':
        source, changed = 'file', 'mutant'
        action = 'rejected.append(name)\n            continue'
    elif name == 'sizing':
        action = 'return dict(mutation=name,refused_by=case)'
    elif name == 'geometry':
        source = 'mutant'
    elif name == 'place':
        action = "evidence['rung2']['rejected'].append([old,new,1])\n            continue"
    pattern = rf'''(?m)^        \w+=(?:json\.loads\()?run\(laser,["']test["'],{source},[^\n]*reject=True'''
    if name == 'place':
        changed = 'prod.replace(prefix+old,prefix+new)'
        pattern = r'(?m)^        bad=test_file\(src, reject=True\)'
    match, = re.finditer(pattern, code)
    branch = f'        if grid_first_mismatch(laser,{source},prod,{changed}):\n            {action}\n'
    code = code[:match.start()] + branch + code[match.start():]
    i = code.index('\ndef ')
    code = code[:i]+'\n'+inspect.getsource(grid_first_mismatch)+'\n'+code[i:]
    compile(code, str(script), 'exec')
    script.write_text(code)


def names(run, laser, work, prod, suite):
    import json
    from pathlib import Path
    refused = []
    path = work/'mutant.lsrk'
    helpers = Path('oracle/private.lsrk').read_text().replace('pub fn test_gd_', 'fn gd_private_')
    for row in Path('oracle/mutations.tsv').read_text().splitlines():
        name, old, new = row.split('\t')
        test = next(t for t in suite if '_'+name in t.splitlines()[0])
        assert prod.count(old) == 1 and old != new
        changed = prod.replace(old,new)
        path.write_text(changed+helpers+test)
        if not grid_first_mismatch(laser, path, prod, changed):
            result = json.loads(run(laser,'test',path,'--json',reject=True))
            assert result['failed'] == 1
        refused.append(row)
    return refused
