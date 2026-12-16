"""Replay one omitted K entry at a time in a separate Wasm instance."""
import json
import re


def instrument(code, cases):
    # Bypass one call at the test-facing boundary. Leave internal calls
    # (for instance a cached lookup used in another operation) intact.
    entries = re.findall(r'(?m)^(?:@export_abi\npub |\t)fn (\w+)\((.*)\) -> (\w+):$', code)
    assert entries
    names = [e[0] for e in entries]
    assert len(names) == len(set(names))
    params = {name: args for name, args, _ in entries}
    for name, args in re.findall(r'(?m)^(?:pub )?fn (\w+)\((.*)\) ->', cases):
        assert name not in params
        params[name] = args
    owner = 'owner CeSnapshotMount:' in code
    # Only tests and their helpers need a selector. For an owner the
    # methods themselves are called exclusively from the tests.
    if owner:
        body, code = code[code.index('owner CeSnapshotMount:'):], code[:code.index('owner CeSnapshotMount:')]
        cases = body + '\n' + cases
    else:
        # Keep the original declarations available to internal callers.
        wrappers = []
        for name, args, result in entries:
            labels = ', '.join(a.split(':')[0].strip()+':' for a in args.split(',') if a)
            wrappers.append(f'fn audit_{name}({args}) -> {result}:\n\treturn {name}({labels})\n')
        code += '\n'
    call = re.compile(r'\b('+'|'.join(map(re.escape,params))+r')\(')
    def inject(m):
        name = m[1]
        args = params[name]
        prefix = 'audit_' if not owner and name in names else ''
        lead = 'audit_id:'
        if args:
            lead += ', '
            if ',' not in args and not re.match(r'\s*(?:edit )?\w+\s*:', m.string[m.end():]):
                lead += args.split(':')[0] + ': '
        return prefix + name + '(' + lead
    # Rewrite calls separately from declarations, including nested calls.
    out = []
    for line in cases.splitlines(True):
        m = re.match(r'^(\s*)(?:pub )?fn (\w+)\((.*)\) -> (\w+):', line)
        if m:
            name = m[2]
            line = line.replace(name+'(',name+'(audit_id: u32'+(', ' if m[3] else ''),1)
            if name.startswith('test_'):
                line = '@export_abi\n' + line.replace('pub fn test_', 'pub fn probe_',1)
        else:
            line = call.sub(inject,line)
        out.append(line)
    if not owner:
        for wrapper in wrappers:
            out.append(wrapper.replace('(', '(audit_id: u32, ' if '() ->' not in wrapper else '(audit_id: u32',1))
    body = ''.join(out)
    for i,(name,_,result) in enumerate(entries,1):
        method = name if owner else 'audit_'+name
        replacement = {'bool':'false','f64':'0.0'}.get(result,'0')
        # Both pinned constructors publish a light viewport. The only
        # distinguishable constant substitution for this method is true.
        if owner and name=='dark':
            replacement = 'true'
        pattern = r'(?m)^(\t?fn '+method+r'\(.*\n(?:\t+facets .*\n)?)'
        indent = '\t\t' if owner else '\t'
        guard = f'{indent}if audit_id=={i}: return {replacement}\n'
        body, count = re.subn(pattern,lambda m:m[1]+guard,body)
        assert count==1,method
    return code+body, names


def exercise(part, code, cases, work, build_wasm, run):
    src = work / ('entries_'+part+'.lsrk')
    source,names = instrument(code,cases)
    src.write_text(source)
    wasm = build_wasm(src)
    result = json.loads(run('node','oracle/entries.js',wasm,json.dumps(names)))
    assert result['entries']==len(names)==len(result['refused']), result
    print(part, 'independent entry omissions refused', len(names))
    return result
