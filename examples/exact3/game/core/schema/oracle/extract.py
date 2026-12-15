def harvest_values(run, rust, work, here, game):
    tests=game/'core/tests'
    (work/'cases.rs').write_text((here/'values.rs').read_text())
    for name in ['declarations','derive_names','data']:
        text=(tests/(name+'.rs')).read_text()
        if name=='declarations':
            text=text.replace('    let found = shape','    crate::path(&shape,a,b);\n    let found = shape')+(here/'declarations.rs').read_text()
        if name=='derive_names':
            text=text.replace('data::decode::<','crate::observe::<')
        if name=='data':
            text=text.replace('decode::<','crate::observe::<')+(here/'extra.rs').read_text()
            text=text.replace('    let mut wire = Wire::default();',
                ''.join(f'    crate::evolve::<{t}>(&Old::shape(),&bytes);\n' for t in ['New','Wider','Narrower'])+'    let mut wire = Wire::default();')
            name='values' 
        (work/(name+'.rs')).write_text(text)
    run(*rust,'--test',work/'cases.rs','-o',work/'cases',cwd=game,log='cases-build.log')
    run('./cases','--test-threads=1',log='cases.log')
    return (work/'values.txt').read_text()
