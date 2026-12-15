"""Exercise independent small faults against the same vector comparisons."""
import csv, os, shlex, subprocess
from pathlib import Path

def sample(root,work,parts,prefix,tests):
    pending=[]
    directory=work/'mutation'
    directory.mkdir(exist_ok=True)
    # The ABI-only type checker dependency is tested by the Cargo width suite.
    # The expression replay uses the exact Plan modules and foundation.
    private=[p for p in parts if not p.startswith('vendor/')]
    deps=[p for p in parts if p.startswith(('vendor/plan/','vendor/num/'))]
    (directory/'head').write_text(prefix+'\n'.join((root/p).read_text().expandtabs(2) for p in deps)+'\n')
    (directory/'tail').write_text(tests)
    for p in private:
        (directory/p).write_text((root/p).read_text())
    replay='if [ -n "${K_SHELL_ENV:-}" ]; then . "$K_SHELL_ENV"; fi; grep -hv "^from " head '+' '.join(private)+' tail > trial.lsrk && "$LASER" test trial.lsrk'
    results={}
    for part in private:
        path=work/(part+'.tsv')
        path.unlink(missing_ok=True)
        log=work/(part+'.mutations')
        with log.open('w') as f:
            cmd=['kmutate',part,'--root','.','--run',replay,'--max','4','--jobs','2','--seed','1243',
                 '--out',str(path)]
            proc=subprocess.run(cmd,cwd=directory,stdout=f,stderr=subprocess.STDOUT)
        assert path.is_file(),log.read_text()[-1200:]
        with path.open() as f:
            rows=list(csv.DictReader(f,delimiter='\t'))
        assert rows and all(r['result'] in ('SURVIVED','refused') for r in rows)
        missed=[r for r in rows if r['result']=='SURVIVED']
        assert proc.returncode==int(bool(missed)),log.read_text()[-1200:]
        print(part,len(rows),'sampled',missed,flush=True)
        pending+=missed
        results[part]=dict(sampled=len(rows),refused=len(rows)-len(missed),command=shlex.join(cmd[:-1])+" ../"+path.name)
    with (root/'mutation-survivors.tsv').open() as f:
        known=list(csv.DictReader(f,delimiter='\t'))
    key=lambda row:tuple(row[k] for k in ['file','line','was','became'])
    assert {key(r) for r in pending}=={key(r) for r in known if r.get('seed')=='1243' and r['reason'].strip()},pending
    return results

def shapes(root,work,tests):
    """Default kmutate sample with just the production shape closure and its tests."""
    import re
    directory=work/'shapes'
    directory.mkdir(exist_ok=True)
    head=(root.parent/'vendor/base/text.lsrk').read_text().split('// Case data')[0].expandtabs(2)
    head+='\nconst CL_NONE'+(root.parent/'foundation/bytes.lsrk').read_text().split('const CL_NONE')[1].split('// A failed append')[0]
    (directory/'head').write_text(head)
    part='shape_types.lsrk'
    (directory/part).write_text((root/part).read_text())
    tail=''.join(m.group() for m in re.finditer(r'(?ms)^(?:pub )?fn (\w+).*?(?=^(?:pub )?fn |\Z)',tests)
                 if 'shape' in m[1] or m[1]=='cl_expressions_unpack')
    assert 'test_cl_expressions_shape_0' in tail
    return focused(root,work,part,directory,tail)

def focused(root,work,part,directory,tail):
    (directory/part).write_text((root/part).read_text())
    (directory/'tail').write_text(tail)
    replay='if [ -n "${K_SHELL_ENV:-}" ]; then . "$K_SHELL_ENV"; fi; grep -hv "^from " head '+part+' tail > trial.lsrk && "$LASER" test trial.lsrk'
    path=work/(directory.name+'.tsv')
    path.unlink(missing_ok=True)
    # The parent releases its two build slots only after its last child exits.
    released=os.environ.get('CL_EXPRESSIONS_RELEASED')
    jobs='4' if released and Path(released).is_file() else '2'
    cmd=['kmutate',part,'--root','.','--run',replay,'--jobs',jobs,'--out',str(path)]
    proc=subprocess.run(cmd,cwd=directory)
    with path.open() as f:
        rows=list(csv.DictReader(f,delimiter='\t'))
    assert rows and all(r['result'] in ('SURVIVED','refused') for r in rows)
    pending=[r for r in rows if r['result']=='SURVIVED']
    assert proc.returncode==int(bool(pending))
    with (root/'mutation-survivors.tsv').open() as f:
        known=list(csv.DictReader(f,delimiter='\t'))
    key=lambda row:tuple(row[k] for k in ['file','line','was','became'])
    assert {key(r) for r in pending}=={key(r) for r in known if r['file']==part and r.get('seed','1')=='1' and r['reason'].strip()},pending
    return dict(sampled=len(rows),refused=len(rows)-len(pending),command=shlex.join(cmd[:-1])+" ../"+path.name)

def static(root,work,tests,parts,prefix):
    import re
    directory=work/'static'
    directory.mkdir(exist_ok=True)
    deps=[p for p in parts if p.startswith('vendor/plan/')]
    (directory/'head').write_text(prefix+'\n'.join((root/p).read_text().expandtabs(2) for p in deps)+'\n')
    words=['static','constant','malformed','diagnostic','binding_cache','record_capacity','message','unpack']
    tail=''.join(m.group() for m in re.finditer(r'(?ms)^(?:pub )?fn (\w+).*?(?=^(?:pub )?fn |\Z)',tests)
                 if any(w in m[1] for w in words))
    assert 'test_cl_expressions_constant_0' in tail and 'test_cl_expressions_malformed_0' in tail
    return focused(root,work,'static_data.lsrk',directory,tail)

def assertions(root,work,tests):
    import re
    directory=work/'assertions'
    directory.mkdir(exist_ok=True)
    head=(root.parent/'vendor/base/text.lsrk').read_text().split('// Case data')[0].expandtabs(2)
    head+='\nconst CL_NONE'+(root.parent/'foundation/bytes.lsrk').read_text().split('const CL_NONE')[1].split('// A failed append')[0]
    head+='\n'+(root.parent/'types.lsrk').read_text()+'\n'
    (directory/'head').write_text(head)
    tail=''.join(m.group() for m in re.finditer(r'(?ms)^(?:pub )?fn (\w+).*?(?=^(?:pub )?fn |\Z)',tests)
                 if any(w in m[1] for w in ('eval','assert','route','unpack')))
    assert 'test_cl_expressions_route_0' in tail and 'test_cl_expressions_evaluation_0' in tail
    return focused(root,work,'asserts.lsrk',directory,tail)

def tagged(root,work,tests,parts,prefix):
    import re
    directory=work/'tagged'
    directory.mkdir(exist_ok=True)
    deps=[p for p in parts if p.startswith('vendor/plan/') or p in ('expr.lsrk','callbacks.lsrk','static_data.lsrk','stmts.lsrk','commands.lsrk','shape_types.lsrk')]
    (directory/'head').write_text(prefix+'\n'.join((root/p).read_text().expandtabs(2) for p in deps)+'\n')
    words=['_enum_','_variant','zero_fields','_tree_check','_code_check','_unpack','_internal_scopes']
    tail=''.join(m.group() for m in re.finditer(r'(?ms)^(?:pub )?fn (\w+).*?(?=^(?:pub )?fn |\Z)',tests)
                 if any(w in m[1] for w in words))
    assert 'test_cl_expressions_enum_case_0' in tail
    return focused(root,work,'tagged_enums.lsrk',directory,tail)

def statements(root,work,tests,parts,prefix):
    import re
    directory=work/'statements'
    directory.mkdir(exist_ok=True)
    deps=[p for p in parts if p.startswith('vendor/plan/') or p in ('expr.lsrk','callbacks.lsrk','static_data.lsrk','tagged_enums.lsrk','commands.lsrk','shape_types.lsrk')]
    (directory/'head').write_text(prefix+'\n'.join((root/p).read_text().expandtabs(2) for p in deps)+'\n')
    words=['statement','fragment','picture','_code_check','_unpack','_internal_scopes']
    tail=''.join(m.group() for m in re.finditer(r'(?ms)^(?:pub )?fn (\w+).*?(?=^(?:pub )?fn |\Z)',tests)
                 if any(w in m[1] for w in words))
    assert 'test_cl_expressions_fragment_0' in tail and 'test_cl_expressions_picture_0' in tail
    return focused(root,work,'stmts.lsrk',directory,tail)

def extra(root,work,tests,parts,prefix,stem):
    """Replay the relevant stock vectors with each remaining production file."""
    import re
    directory=work/stem
    directory.mkdir(exist_ok=True)
    part=stem+'.lsrk'
    if stem=='commands':
        deps=[]
        words=['_check_cmd','_invalid_command','test_cl_expressions_command_']
        required='test_cl_expressions_command_0'
    elif stem=='limits':
        deps=[]
        words=['_limit_']
        required='test_cl_expressions_limit_0'
    elif stem=='templates':
        deps=[p for p in parts if p.startswith('vendor/num/')]
        words=['_template_','_unpack']
        required='test_cl_expressions_template_0'
    else:
        assert stem in ('callbacks','expr','callback_scope')
        deps=[p for p in parts if (p.startswith('vendor/plan/') or
              p in ('expr.lsrk','callbacks.lsrk','callback_scope.lsrk','static_data.lsrk','tagged_enums.lsrk',
                    'stmts.lsrk','commands.lsrk','shape_types.lsrk')) and p!=part]
        words=['_tree_', '_code_check','_unpack','_internal_scopes','_budget','_operands','_overrides',
               '_status_', '_guard_check','_guards_', '_typed_binary','_ternary_', '_callable',
               '_checked_scope', '_callback_', '_expr_']
        required='test_cl_expressions_tree_0'
        if stem=='callback_scope':
            words=['_callback_']
            required='test_cl_expressions_callback_0'
    (directory/'head').write_text(prefix+'\n'.join((root/p).read_text().expandtabs(2) for p in deps)+'\n')
    tail=''.join(m.group() for m in re.finditer(r'(?ms)^(?:pub )?fn (\w+).*?(?=^(?:pub )?fn |\Z)',tests)
                 if any(w in m[1] for w in words))
    assert required in tail
    return focused(root,work,part,directory,tail)
