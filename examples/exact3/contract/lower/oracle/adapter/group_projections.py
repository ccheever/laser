"""Install group projections against the parent's single cl_ffi library."""
from pathlib import Path
import re, runpy, shutil

root=Path(__file__).resolve().parents[2]


def sources(lower):
    # The standalone sources installer also builds its own crate and runs
    # Cargo. Reuse its modules here with just the pinned type declarations.
    here=root/'sources/oracle/adapter'
    with (lower/'lib.rs').open('a') as f:
        f.write('\nmod graph;\nmod pack;\n')
    for module in sorted(here.glob('*.rs')):
        path=lower/module.name
        original=path.read_text() if path.exists() else ''
        body=module.read_text()
        if module.stem=='pack':
            body+=(here/'index.inc').read_text()
        if module.stem=='surface_signatures':
            body=original[original.index('/// A surface argument'):original.index('#[derive(Clone, Copy)]')]+body
        if module.stem=='fetches':
            imports=original[:original.index("/// Fetch's forbidden")]
            imports=imports.replace('SourceForm, ', '').replace('Bare, Number, Quoted','Bare, Quoted')
            imports=imports.replace('paging_query_collision, paging_query_param_ok, parse_field_pointer, ','')
            declarations=original[original.index('/// A declaration, checked'):original.index('/// The parameters')]
            signatures=original[original.index('type Signatures'):original.index('/// Where an action')]
            body=imports+declarations+signatures+body
        if '#[cfg(test)]' in original:
            body+='\n'+original[original.index('#[cfg(test)]'):]
        path.write_text(body)


def termination(lower):
    here=root/'term/oracle'
    path=lower/'termination.rs'
    original=path.read_text()
    public=original[original.index('pub const LIST_STEP_LIMIT'):original.index('impl SiteBound')]
    bridge=(here/'adapter/bridge.rs').read_text()
    assert bridge.count('use term_abi as k;')==bridge.count('// PUBLIC_DATA')==1
    bridge=bridge.replace('term_abi','cl_ffi').replace('// PUBLIC_DATA',public.replace(': Remedies,',': u8,'))
    harness=(here/'plans.rs').read_text()
    bridge+='\n#[cfg(test)]\n'+harness[harness.index('fn input('):harness.index('fn words(')]
    path.write_text(bridge)
    # Only the two original test modules and the projection are compiled.
    sub=lower/'termination'
    (sub/'coverage').mkdir(exist_ok=True)
    projection=(here/'adapter/plan.rs').read_text().split('#[cfg(oracle)]')[0]
    (sub/'projection.rs').write_text(projection)


def transforms(lower):
    here=root/'transforms/oracle/adapter'
    with (lower/'lib.rs').open('a') as f:
        f.write('\nmod projection;\n#[path="tree.rs"] mod tx_tree;\n')
    for module in sorted(here.glob('*.rs')):
        path=lower/module.name
        original=path.read_text() if path.exists() else ''
        body=module.read_text()
        if module.stem=='native_typed':
            declaration=original[original.index('/// What marks'):original.index('pub(crate) fn declared')]
            k=(here.parents[1]/'native_typed.lsrk').read_text()
            marker=re.search(r'CL_EVENT_MARKER: Slice\[u8\]=b("[^"]+")',k)[1]
            declaration,n=re.subn('EVENT_MARKER: &str = ".*?"','EVENT_MARKER: &str = '+marker,declaration)
            assert n==1 and body.count('// DECLARATION')==1
            body=body.replace('// DECLARATION',declaration)
        if '#[cfg(test)]' in original:
            body+='\n'+original[original.index('#[cfg(test)]'):]
        path.write_text(body)


def warnings_layout(lower):
    here=root/'warnings_layout/oracle/adapter'
    target=lower/'warnings'
    for name in ('projection.rs','view.rs','checked.rs','drag.rs'):
        shutil.copyfile(here/name,target/name)
    with (lower/'warnings.rs').open('a') as f:
        f.write('\nmod projection;\nmod forward;\n')
    # The group also supplies a private vector test. Append it only when
    # compiling the other supplemental probes, after the stock suites.
    forward=(here/'forward.rs').read_text()
    i=forward.index('#[cfg(test)]\n#[test]\nfn layout_abi()')
    assert forward.count('wl_ffi::')==1
    (target/'forward.rs').write_text(forward[:i].replace('wl_ffi::','cl_ffi::'))
    runpy.run_path(str(here/'integrate.py'))['replace'](lower,target)
    return forward[i:]


def assets(lower,overlay,work):
    # Reuse the same provider as the standalone asset adapter. The
    # parent supplies the generated binding crate via Cargo's --extern.
    from contextlib import chdir
    here=root/'assets/oracle/adapter'
    svg=overlay/'host/svg-file'
    (work/'svg.rs').write_text('pub use cl_ffi::ffi;\n')
    with chdir(root/'assets/vendor/svg'):
        runpy.run_path('oracle/integrate.py')['adapt'](svg,work)
    (svg/'build.rs').unlink()
    for name in ('css','lib','lower'):
        path=svg/'src'/(name+'.rs')
        body,marker,tests=path.read_text().partition('#[cfg(test)]\nmod tests')
        body=re.sub(r'(buf|keys|values|doc\.warnings)\.len\(\) as u32',
                    r'u32::try_from(\1.len()).expect("SVG offset exceeds u32")',body)
        body=re.sub(r'\b(rel|len) as u32',r'u32::try_from(\1).expect("SVG output exceeds u32")',body)
        path.write_text(body+marker+tests)
    # The asset shims project syntax rows through the same document
    # module as the standalone assets installer.
    shutil.copyfile(here.parent/'document.rs',lower/'asset_document.rs')
    with (lower/'lib.rs').open('a') as f:
        f.write('\nmod asset_document;\n')
    starts={'font_axes':'/// The `wght`','confined':'/// The bytes of',
            'icon_svg':'/// The fix for a property','icons':'impl Resolved'}
    for module in sorted(here.glob('*.rs')):
        path=lower/('icons/confined.rs' if module.stem=='confined' else module.name)
        original=path.read_text()
        marker=starts.get(module.stem)
        body=original[:original.index(marker)] if marker else ''
        if module.stem=='icons':
            k=(here.parents[1]/'icons.lsrk').read_text()
            template,=[line for line in k.splitlines() if line.startswith('const CL_ICONS_TEMPLATE:')]
            body+='pub(crate) const TEMPLATE:&str='+template.split('=b',1)[1]+';\n'
        body+=module.read_text().replace('asset_ffi','cl_ffi')+'\n'
        test=re.search(r'#\[cfg\((?:all\()?test[^\n]*\]\n(?:pub\(crate\) )?mod tests',original)
        if test:
            body+=original[test.start():]
        path.write_text(body)


def function_loans(lower):
    # Styles, values and sources install call sites after the expression
    # adapter has moved lookups into K. get() now returns the pair by value.
    edits={
        'states.rs':('fns.get(f).map(|(_,b)|*b)', 'fns.get(f).map(|(_,b)|b)'),
        'values/style_syntax.rs':('self.fns.get(name).copied()', 'self.fns.get(name)'),
        # Graph::project still takes a sorted loan. Source names index
        # only pairs selected by the K function lookup, including repeats.
        'resource_args.rs':('&self.fns,',"""&self.collection_file.fns.iter().filter_map(|decl| {
                        self.fns.get(&decl.name).map(|pair| (decl.name.as_str(),pair))
                    }).collect(),"""),
    }
    for name,(before,after) in edits.items():
        path=lower/name
        text=path.read_text()
        assert text.count(before)==1,name
        path.write_text(text.replace(before,after))


def collections(lower):
    here=root/'collections/oracle/adapter'
    path=lower/'collection.rs'
    original=path.read_text()
    a=original.index('/// Refuse publication')
    b=original.index('fn is_virtual_list',a)
    staged=original[:a]+(here/'port.rs').read_text()+'\n'+original[b:]
    # The expression projection changed fns.get to return a pair by value.
    # This call belongs to the collection visitor in the combined build.
    lookup='self.fns.get(name)'
    assert staged.count(lookup)==1
    path.write_text(staged.replace(lookup,'self.collection_function(name)'))
    # Expressions already split PlanBuilder::code at the interning
    # boundary. Both consumers need the same pool for complete bodies.
    builder=lower.parents[2]/'plan/src/builder.rs'
    code=builder.read_text()
    if 'pub fn expressions_body(' in code:
        marker='    /// Intern a complete body assembled by the K evaluation adapter.'
        assert code.count(marker)==1 and 'pub fn collection_body(' not in code
        builder.write_text(code.replace(marker,"""    /// Intern a complete body from the typed collection visitor.
    pub fn collection_body(&mut self, bytes: Vec<u8>) -> Code {
        self.expressions_body(bytes)
    }

"""+marker))
    runpy.run_path(str(here/'install.py'))['install'](lower)
    # The joint cl_col_reach calls the locale parser internally.
    # Check every accepted reply against the public locale bindings,
    # including the normalized bytes and the number in each field.
    content=path.read_text()
    reach='k::cl_col_reach(bytes,text.is_some(),virtualized,&mut vec![0;bytes.len()]).unwrap()'
    assert content.count(reach)==1
    path.write_text(content.replace(reach, """
            let mut normalized = vec![0; bytes.len()];
            let result = k::cl_col_reach(bytes, text.is_some(), virtualized, &mut normalized).unwrap();
            if result == 0 {
                let Expr::Str(margin, _) = crate::intersect::margin(&a.value, a.span).unwrap()
                    else { panic!("expected a normalized margin") };
                assert_eq!(margin.as_bytes(), normalized);
                for part in margin.split_ascii_whitespace() {
                    let digits = part.strip_suffix("px").or_else(|| part.strip_suffix('%')).unwrap();
                    assert!(crate::intersect::css_number(digits));
                }
            }
            result"""))
    origin=(here/'origin.rs').read_text()
    probes=''
    for module in ('abi_edges','work_abi'):
        marker='#[cfg(test)]\nmod '+module+';\n'
        assert origin.count(marker)==1
        origin=origin.replace(marker,'')
        probes+=marker
    assert '#[cfg(test)]\nmod work;' in origin
    (lower/'origin.rs').write_text(origin)
    shutil.copyfile(here/'actions.rs',lower/'origin/actions.rs')
    return probes


def collection_probes(lower,probes):
    here=root/'collections/oracle/adapter'
    w=lower/'origin'
    original=(w/'work.rs').read_text()
    tests=re.findall(r'(?ms)^#\[test\]\nfn .*?^\}',original)
    assert tests and len(tests)==original.count('#[test]')
    (w/'work_abi.rs').write_text((here/'work.rs').read_text()+'\n'+'\n'.join(tests)+'\n')
    shutil.copyfile(here/'edges.rs',w/'abi_edges.rs')
    with (lower/'origin.rs').open('a') as f:
        f.write('\n'+probes)


def graphics(lower):
    path=lower/'svg.rs'
    text=path.read_text()
    start=text.index('/// What an SVG container may hold')
    end=text.index('/// SVG length attributes CSS cannot set',start)
    text=text[:start]+text[end:]
    for name,args in [
        ('is_element','tag.as_bytes()'),
        ('in_svg','inside, parent_tag.unwrap_or_default().as_bytes()'),
        ('is_length_prop','attr.as_bytes()'),
    ]:
        start=text.index('{',text.index('pub(crate) fn '+name+'('))+1
        end=text.index('\n}',start)
        text=text[:start]+f'\n    cl_ffi::cl_svg_{name}({args}).unwrap()'+text[end:]
    start=text.index('{',text.index('pub(crate) fn check_svg_content('))+1
    end=text.index('\n}',start)
    # The group owns the ordered refusal selection. Reuse the pinned
    # diagnostic literals verbatim while the ABI returns a numeric code.
    messages=re.findall(r'format!\(\s*("[^"]+")\s*\)',text[start:end])
    assert len(messages)==3
    body='''
    let parent=parent_tag.unwrap_or_default();
    let code=cl_ffi::cl_svg_content(tag.as_bytes(), in_svg, parent_tag.is_some(), parent.as_bytes()).unwrap();
    let message=match code {
        0 => return Ok(()),
''' + ''.join(f'        {i} => format!({msg}),\n' for i,msg in enumerate(messages,1))+'''        _ => panic!("invalid SVG content status"),
    };
    err("lower-svg-content", message, span)'''
    path.write_text(text[:start]+body+text[end:])
