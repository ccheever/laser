from pathlib import Path
from jobs import section, test

def exclusions(rust):
    tail=section(rust,') && resident.is_none()\n            && origin.is_none()', 'if worker_engine {')
    conditions=[s.strip().rstrip(';') for s in tail.split('&&')[1:]]
    assert conditions.pop()=='selected_inputs.is_some()'
    assert len(conditions)==33
    return [s[1:] if s.startswith('!') else s.replace('.is_none()', '.is_some()') for s in conditions]

def harvest(tree,work,run):
    rust=(tree/'apple/tool/src/build.rs').read_text()
    link=(tree/'apple/tool/src/build/swift_link.rs').read_text()
    driver=Path('oracle/session.rs').read_text()
    driver=driver.replace('// PREFIX',link[link.index('impl CapturedInputs {'):])
    driver=driver.replace('// CREATE',section(rust,'let mut create = match','if let Some(dialogs)'))
    driver=driver.replace('// HEADER',section(rust,'if resident.is_none() && selected_inputs.is_some() && origin.is_none() && !worker_engine','let measure = if text_styles'))
    guards=exclusions(rust)
    body=section(rust,') && resident.is_none()\n            && origin.is_none()', 'if worker_engine {')[1:].strip().rstrip(';')
    for i,guard in enumerate(guards):
        condition=guard.replace('.is_some()', '.is_none()') if guard.endswith('.is_some()') else '!'+guard
        body=body.replace('&& '+condition+'\n','&& !excludes['+str(i)+']\n')
    driver=driver.replace('/* WORKER */',body)
    (work/'session.rs').write_text(driver)
    run(['rustc','--edition=2021','session.rs'])
    return run(['./session'])

def tests(lit):
    source=Path('oracle/session.lsrk').read_text()
    for line in Path('oracle/session.tsv').read_text().splitlines():
        name,index,answer=line.split('\t')
        if name=="header": answer=answer[1:]
        expected=answer if name=='worker' else lit(answer.replace('\\n','\n').encode())
        source+=test(name+'_'+index, f'\treturn at_products_{name}_case(i: {index}, expected: {expected})')
    return source

def install(text):
    # Supply raw observations in source order. Capture retains the plan
    # and the optional dialog rewrite still runs before the C declaration.
    guards=exclusions(text)
    flags=',\n'.join('('+expr+') as u8' for expr in guards)
    start=text.index('let worker_engine = swift_hooks::worker_engine_enabled(')
    cut=text.index(') && resident.is_none()', start)
    end=text.index('if worker_engine {',cut)
    text=text[:start]+text[start:cut].replace('let worker_engine =','let enabled_worker =')+''');
        let worker_engine=k::at_products_worker(enabled_worker,selected_inputs.is_some(),&[
'''+flags+'''
        ]).unwrap();
        '''+text[end:]
    text=text.replace('if origin.is_some() && !(text_styles && (scroll || reports)) {', '''
        let capture=k::at_products_capture(origin.is_some(),text_styles,scroll,reports,canvas,reloadable).unwrap();
        if capture==3 {''')
    text=text.replace('selected_inputs = if canvas {','selected_inputs = if capture==0 {').replace(
        '} else if reloadable {\n            Some(captured_inputs::CapturedInputs', '} else if capture==1 {\n            Some(captured_inputs::CapturedInputs')
    start=text.index('let mut create = match')
    end=text.index('if let Some(dialogs)',start)
    text=text[:start]+'''let mut create=String::from_utf8(products::bytes(|dst|
            k::at_products_create(resident.is_some(),selected_inputs.is_some(),companion,
                text_styles,scroll,reports,dst).unwrap())).unwrap();
        '''+text[end:]
    start=text.index('if resident.is_none() && selected_inputs.is_some() && origin.is_none() && !worker_engine')
    end=text.index('let measure = if text_styles',start)
    return text[:start]+'''header+=&String::from_utf8(products::bytes(|dst|
            k::at_products_declaration(resident.is_some(),selected_inputs.is_some(),origin.is_some(),
                worker_engine,text_styles,create.as_bytes(),dst).unwrap())).unwrap();
        '''+text[end:]
