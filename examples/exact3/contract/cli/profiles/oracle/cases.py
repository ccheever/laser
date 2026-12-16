"""Rebuild views for the original control and screen-lock integration cases."""
import json, re, shutil, sys
from pathlib import Path
from check import work, rust, oracle, laser, compile_rs, run, record, lit, steps

def collect():
    test=rust/'contract/cli/tests/it'
    controls=(test/'control_roles.rs').read_text()
    names=re.findall(r'#\[test\]\s*fn (\w+)\(',controls)
    controls=controls.replace('#[test]','').replace('    dir.join("app.contract")\n}',
        '    super::capture(&dir,name,view,design);\n    dir.join("app.contract")\n}')
    path=work/'cases'
    path.mkdir(exist_ok=True)
    (path/'controls.rs').write_text(controls+'\npub fn all(){'+' '.join(n+'();' for n in names)+'}')
    view=(work/'view.rs').read_text().replace('_ => self.leaf(16, span, ""),','''Expr::None(_) => self.leaf(16,span,"none"),
            Expr::Bool(b,_) => self.leaf(16,span,if *b {"true"} else {"false"}),
            _ => self.leaf(16,span,""),''').replace('                self.expr(a);','''                if let Expr::Ternary(guard, ..) = e {self.expr(guard);}
                self.expr(a);''').replace('            v.nodes(&c.view, profile);','''            for state in &c.states {
                let row=v.begin(17,state.span,state.name.as_bytes());
                v.expr(&state.expr);
                v.end(row);
            }
            v.nodes(&c.view, profile);''')
    (path/'case_view.rs').write_text(view)
    wake=(test/'wakelock.rs').read_text()
    props=re.findall(r'assert_eq!\(prop\("(\w+)"\).as_deref\(\), Some\("(\w+)"\)\);',wake)
    assert len(props)==3
    (path/'props.txt').write_bytes(b'\0'.join(v.encode() for pair in props for v in pair))
    snippets=['fn main(){controls::all();']
    snippets.append((work/'fixtures.rs').read_text().split('controls::all();')[1].rsplit('}',1)[0])
    case=wake.split('fn test_steps_read_the_holder_record()')[1]
    snippets.append('script('+re.search(r'let src = (".*");',case)[1]+');')
    snippets.append(re.search(r'for bad in .*?\{',case)[0]+'script(&'+re.search(r'contract::tests\(&((?:format!).*?)\).unwrap_err',case)[1]+');}')
    snippets.append('script('+re.search(r'assert!\(contract::tests\((".*")\)',case)[1]+');}')
    (path/'case_inputs.rs').write_text('\n'.join(snippets))
    shutil.copyfile(work/'refusal.rs',path/'refusal.rs')
    shutil.copytree(work/'snapshot',path/'snapshot',dirs_exist_ok=True)
    shutil.copyfile(oracle/'cases.rs',path/'main.rs')
    compile_rs('case_inputs',source=path/'main.rs')
    return run(2,'case_data',['./case_inputs'])

def replay(group, files, mutants):
    from join import dependencies
    src=Path('walk.lsrk').read_text()+'\n'+(oracle/'case_common.lsrk').read_text()+'\n'+(oracle/(group+'.lsrk')).read_text()
    extra=[f for folder in ['lower','libm','forma'] for f in (oracle/'vendor'/folder).glob('*.lsrk')]
    src=dependencies(src,extra)+'\n'+src
    src=re.sub('(?m)^ +',lambda m:'\t'*(len(m[0])//2),src)
    tests=[]
    for file in files:
        for idx,raw in enumerate((oracle/(file+'.tsv')).read_text().splitlines()):
            tag,*inputs,answer=raw.split('\t')
            fn={'W':'lock','S':'script','C':'role'}[tag]
            params={'W':['s'],'S':['src'],'C':['s','lines','hosts','design']}[tag]
            if tag=='C': inputs.pop(0)
            assert len(params)==len(inputs)
            args=''.join(f'{key}: {lit(bytes.fromhex(value))}, ' for key,value in zip(params,inputs))
            expected=bytes.fromhex(answer) if answer!='-' else b''
            tests.append(f"""pub fn test_cli_profiles_{file}_{idx}() -> bool:
\tfacets no_gc, fuel
\tvar dst: FixedArray[u8,1024]=fixed_new()
\tlet n=cli_case_{fn}({args}edit dst: dst.as_mut_slice())
\treturn n=={len(expected)} and dst.as_slice().eq_at(0,{lit(expected)})
""")
    combined=src+'\n'+'\n'.join(tests)
    (work/(group+'.lsrk')).write_text(combined)
    run(2,group+'_cases',[laser,'test',group+'.lsrk'])
    assert steps['2'][-1]['passed']==len(tests)
    for label,old,new in mutants:
        assert src.count(old)==1,old
        name=group+'_'+label
        (work/(name+'.lsrk')).write_text(combined.replace(old,new,1))
        run(2,name,[laser,'test',name+'.lsrk'],reject='case_'+group)


def locks():
    replay('locks',['locks','steps'],[
        ('guard','value, key: b"true"','value, key: b"false"'),
        ('invalid','if not found:', 'if found:'),
        ('holder','if held: p=', 'if not held: p='),
        ('alias','if alias!=CL_NONE:', 'if false:'),
    ])


def sweep():
    from join import dependencies
    script=(oracle/'locks.lsrk').read_text().split('@export_abi')[1]
    put=Path('walk.lsrk').read_text().split('fn cli_pr_put(')[1].split('fn cli_pr_copy')[0]
    decimal=(oracle/'case_common.lsrk').read_text().split('fn cli_case_decimal(')[1]
    src='const CLI_PR_FULL: u32=0xffffffff\nfn cli_pr_put('+put+'fn cli_case_decimal('+decimal+'\n@export_abi'+script
    src=re.sub('(?m)^ +',lambda m:'\t'*(len(m[0])//2),dependencies(src))+'\n'+src
    (work/'script.lsrk').write_text(src)
    run(2,'script_build',[laser,'build','script.lsrk','--release','--lean','--emit-abi','case-abi','--static-lib','libscript.a'])
    code=(oracle/'cases.rs').read_text()
    (work/'answer.rs').write_text(code[code.index('fn script_answer'):code.index('fn script(')])
    shutil.copyfile(oracle/'script_sweep.rs',work/'script_sweep.rs')
    compile_rs('script_sweep','script',source=work/'script_sweep.rs')
    answer=run(2,'script_sweep',['./script_sweep'])
    counts=answer.split()
    metrics={counts[i]:int(counts[i+1]) for i in range(0,len(counts),2)}
    assert metrics['inputs']>=1000000 and 0<metrics['refusals']<metrics['inputs']
    steps['2'][-1].update(metrics)


def roles():
    replay('roles',['roles'],[
        ('ownership','if a==s.len: a=', 'if a!=s.len: a='),
        ('inherit','if value==s.len: return around','if value==s.len: return false'),
        ('branches','let name=cli_case_arm(s:, expr: cls, branch:)', 'let name=cli_case_arm(s:, expr: cls, branch: 1)'),
        ('disabled','if disabled: return 7','if disabled: return 8'),
        ('contrast','f64_from_bits(best)>=3.0','f64_from_bits(best)>=1.0'),
        ('grouping','if prior: p=', 'if not prior: p='),
    ])


if __name__=='__main__':
    data=collect()
    for tag,name,count in [('C','roles',28),('W','locks',6),('S','steps',7)]:
        rows=[l for l in data.splitlines() if l.startswith(tag+'\t')]
        assert len(rows)==count,(name,len(rows))
        record(name, ''.join(l+'\n' if not l.endswith('\t') else l+'-\n' for l in rows))
    locks()
    roles()
    sweep()
    (work/"cases.json").write_text(json.dumps(steps["2"],indent=2))
