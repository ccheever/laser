"""Stage the params adapter without its private workspace or library.

Keep the installation section in sync with params/oracle/adapter/run.py.
The group owns the Rust fragments and required.tsv. Check the installed
call counts before building the combined workspace.
"""
from collections import Counter
from pathlib import Path
import re, runpy

adapter=Path(__file__).resolve().parents[2]/'params/oracle/adapter'


def install(lower,tree,overlay):
    required=runpy.run_path(str(adapter.parent/'skip.py'))['required'](adapter)
    replaced=[]
    def replace(module,bindings):
        path=lower/(module+'.rs')
        original=path.read_text()
        content=original
        src=(adapter/(bindings+'.rs')).read_text()
        for part in re.finditer(r'(?ms)^(?:pub(?:\(crate\))? )?fn (\w+)\b.*?^}',src):
            name=part[1]
            pattern=r'(?ms)^(?:pub(?:\(crate\))? )?fn '+name+r'\b.*?^}'
            mark=f'{module}::{name}'
            traced=part[0].replace('{','{\n    cl_ffi::trace_once!("'+mark+'");',1)
            content,n=re.subn(pattern,lambda _:traced,content)
            assert n==1,name
            replaced.append(module+'::'+name)
        if '#[cfg(test)]' in original:
            assert content.endswith(original[original.index('#[cfg(test)]'):])
        path.write_text(content)
    replace('params','names')
    path=lower/'params.rs'
    replace('params','entries')
    shown=(adapter/'shown.rs').read_text()
    text,n=re.subn(r"(?ms)^pub struct Shown .*?^impl Shown .*?^}",lambda _:shown,path.read_text())
    assert n==1
    path.write_text(text)
    replaced.extend(['params::Shown::new','params::Shown::local','params::Shown::text'])
    method=(adapter/'resolve.rs').read_text()
    text,n=re.subn(r"(?ms)^pub struct Resolver<'a> .*?^impl<'a> Resolver<'a> .*?^}",lambda _:method,path.read_text())
    assert n==1
    path.write_text(text)
    replaced.extend("params::Resolver::"+name for name in ["new","resolve","names_a_param","lines"])
    replace('params/rewrite','word')
    replace('params/rewrite','owner')
    # Keep the Rust AST visitor and replace only the reachability computation.
    path=lower/'params/rewrite.rs'
    s=path.read_text()
    start=s.index('    let mut out: Vec<(String, Vec<usize>)>',s.index('fn owners('))
    end=s.index('\n}',start)
    s=s[:start]+'''
    let (mut names,mut indices)=(Vec::new(),Vec::new());
    for (i,c) in file.components.iter().enumerate(){
        classes(&c.view,&mut names);
        indices.resize(names.len(),u32::try_from(i).unwrap());
    }
    grouped(&names,&indices)
''' + s[end:]
    s=s.replace('#[cfg(test)]',(adapter/'groups.rs').read_text()+'\n#[cfg(test)]',1)
    replaced.append('params/rewrite::owners grouping')
    # The component and owned-style collectors use the same read grammar.
    for name, section in [('s', 'fn read(c:'), ('text', 'pub fn unused(')]:
        start=s.index(name+'.split(|c: char|',s.index(section))
        end=s.index('.map(str::to_string)',start)
        assert 'starts_with(PREFIX)' in s[start:end]
        s=s[:start]+'param_words('+name+')'+s[end:]
        replaced.append('params/rewrite::'+name+' read words')
    begin=s.index('        let words = |text:',s.index('pub fn unused('))
    end=s.index('                errors.push(',begin)
    s=s[:begin]+"""
        let keys: Vec<_> = c.params.list.iter().map(|p|token_name(&identity,&p.name)).collect();
        let pairs = cl_ffi::pairs(keys.iter().zip(&c.params.list).map(|(k,p)|(k.as_str(),p.default.as_str())));
        let mut marks=vec![0;4*keys.len()];
        let mut missing=vec![0;keys.len()];
        let n=cl_ffi::cl_params_unused(&pairs,reached.join(" ").as_bytes(),&mut marks,&mut missing).unwrap();
        cl_ffi::trace_once!("params/rewrite::unused marks");
        for &index in &missing[..n as usize] {
            let p=&c.params.list[index as usize];
            {
""" + s[end:]
    path.write_text(s)
    replaced.append("params/rewrite::unused marks")
    replace('motion','motion')
    replace('var_tokens','vars')
    replace('var_tokens','refusal')
    replace('scale','scale')
    with (lower/'scale.rs').open('a') as f:
        f.write((adapter/'columns.rs').read_text())
    # Fold and parse stay with Forma. Only the fold choice and the ordered
    # selections cross this adapter.
    path=lower/'motion.rs'
    s=path.read_text()
    a=s.index('        Expr::Template',s.index('fn rewrite('))
    b=s.index('        Expr::Ternary',a)
    s=s[:a]+'        Expr::Template(parts,span)=>template(parts,*span,tokens,sites),\n'+s[b:]
    s=s.replace('#[cfg(test)]',(adapter/'template.rs').read_text()+'\n#[cfg(test)]',1)
    replaced.append('motion::rewrite template')
    begin=s.index('    let mut folded_for_motion:')
    end=s.index('    let var_tokens =',begin)
    s=s[:begin]+"""
    let policy=cl_ffi::cl_motion_tokens_and_var_tokens(design.is_some(),design_parsed,
        !packages.is_empty(),merged.is_some(),!params.is_empty(),theme.is_some()).unwrap();
    cl_ffi::trace_once!("motion::tokens_and_var_tokens policy");
    let folding=if policy&1!=0 {
        let mut d=merged.unwrap_or_default();
        crate::params::add_to(&mut d,params,components);
        crate::theme::stand_in_profiles(&mut d);
        forma::check_design(d,crate::theme::vocab_ref()).ok()
    } else {None};
    let motion_tokens=folding.as_ref().map(motion_projection).unwrap_or_default();
    let reusable=folding.as_ref().filter(|_|policy&2!=0);
""" + s[end:]
    path.write_text(s.replace('#[cfg(test)]',(adapter/'fold.rs').read_text()+'\n#[cfg(test)]',1))
    replaced.extend(["motion::tokens selection","motion::tokens_and_var_tokens policy"])
    path=lower/'var_tokens.rs'
    s=path.read_text()
    begin=s.index('            let names = folding')
    end=s.index('            return Tokens',begin)
    s=s[:begin]+"""
            let decls=folding.design.tokens.iter().map(|d|d.name.value.clone()).collect::<Vec<_>>();
            let kinds=folding.tokens.iter().map(|t|t.kind).collect::<Vec<_>>();
            let names=variable_projection(&decls,Some(&kinds),true);
""" + s[end:]
    begin=s.index('            .filter(|kinds| kinds.len()')
    end=s.index('        Tokens {',begin)
    s=s[:begin]+""";
        let names=variable_projection(&names,kinds.as_deref(),false);
""" + s[end:]
    path.write_text(s.replace('#[cfg(test)]',(adapter/'declarations.rs').read_text()+'\n#[cfg(test)]',1))
    replaced.append("var_tokens::Tokens::from_parsed selection")
    for name in ['motion','params','params/rewrite','scale','var_tokens']:
        src=Path('contract/lower/src')/(name+'.rs')
        original=(tree/src).read_text()
        if '#[cfg(test)]' in original:
            assert (overlay/src).read_text().endswith(original[original.index('#[cfg(test)]'):])

    modules=['params','params/rewrite','scale','motion','var_tokens']
    hits=Counter()
    for module in modules:
        body=(lower/(module+'.rs')).read_text()
        hits.update(re.findall(r'cl_ffi::(cl_\w+)\(',body))
    expected=Counter(line.split('\t')[1] for line in (adapter/'required.tsv').read_text().splitlines()
                     if line and not line.startswith('#'))
    if hits!=expected:
        raise ValueError(f'Parameter calls missing {expected-hits}, extra {hits-expected}')
    return required,(adapter/'abi.rs').read_text()
