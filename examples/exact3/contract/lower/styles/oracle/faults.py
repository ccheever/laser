"""Replay each independent edit under its own name with the original input bytes."""
import re

# Skip string literals and comments when finding and renaming calls.
token = re.compile(r'b?"(?:[^"\\]|\\.)*"|//[^\n]*|\b[A-Za-z_]\w*\b')
declaration = re.compile(r'^(?:@export_abi\n)?(?:pub )?(?:fn|const|sum|record) (\w+)', re.M)


def split(text):
    found = list(declaration.finditer(text))
    parts = {}
    for i, match in enumerate(found):
        key = match[1]
        assert key not in parts, key
        parts[key] = text[match.start():found[i+1].start() if i+1<len(found) else len(text)]
    return parts


def instance(body, suite, index, before, after):
    assert body.count(before)==1 and before!=after, before
    blocks = split(body+suite)
    mutated = split(body.replace(before,after)+suite)
    assert blocks.keys() == mutated.keys()
    changed = {key for key in blocks if blocks[key]!=mutated[key]}
    assert len(changed)==1, changed
    refs = {key: set(token.findall(text)) & blocks.keys() for key,text in mutated.items()}
    # Copy only the callers of the seeded declaration and their own callers.
    while True:
        more = {key for key, names in refs.items() if names & changed} - changed
        if not more:
            break
        changed.update(more)
    tests = [name for name in changed if name.startswith('test_cl_styles_')]
    assert tests, (index, before)
    rename = {key: (f'test_cl_styles_seed{index}_'+key[15:] if key in tests else f'seed{index}_'+key)
              for key in changed}
    text = ''.join(v for k,v in mutated.items() if k in changed)
    return token.sub(lambda m:rename.get(m[0],m[0]), text)


def copies(body, cases, replay, seeds, indices, window):
    for i in indices:
        tag, before, after = seeds[i]
        rows = cases[tag][window[0]:window[1]]
        suite = replay({tag:rows})
        yield i, instance(body, suite, i, before, after)


def batches(copies, max_bytes=1100000):
    batch = []
    size = 0
    for i,copy in copies:
        if batch and (size+len(copy)>max_bytes or len(batch)>=16):
            yield batch
            size=0
            batch=[]
        size+=len(copy)
        batch.append((i,copy))
    if batch:
        yield batch


def exercise(work, run, laser, prefix, body, replay, cases, seeds):
    # The unmodified suite ran in full before this function. Stop looking for
    # a counterexample to a given edit only when a named test has failed.
    control = prefix + body + replay({})
    pending = list(range(len(seeds)))
    witnesses = {}
    for start, end in ((0, 48), (48, 240), (240, None)):
        candidates = [i for i in pending if start < len(cases[seeds[i][0]])]
        for group in batches(copies(body, cases, replay, seeds, candidates, (start,end))):
            keys = {i for i, _ in group}
            name = f'mutants_{min(keys)}_{start}'
            source = control + '\n' + '\n'.join(copy for i, copy in group)
            (work/'mutant.lsrk').write_text(source)
            result = run(laser,'test','mutant.lsrk',success=False,log=name)
            log = result.stdout
            assert '3-arm parity' in log, log[:600]
            assert 'FuelExhausted' not in log and 'Pilot steps' not in log, log[-600:]
            assert not re.search(r'FAIL test_(?!cl_styles_seed)', log), log[:600]
            failed = re.findall(r'FAIL (test_cl_styles_seed(\d+)_\w+):', log)
            assert bool(result.returncode) == bool(failed), log[-600:]
            for test, index in failed:
                assert int(index) in keys
                witnesses.setdefault(int(index), dict(test=test, first_input=start))
            print(name, 'refused', sorted(keys.intersection(witnesses)), flush=True)
        pending = [i for i in pending if i not in witnesses]
        if not pending:
            break
    if pending:
        raise AssertionError(f'mutations survived all replay cases: {pending}')
    return [witnesses[i] for i in range(len(seeds))]
