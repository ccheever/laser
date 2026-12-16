"""Generate a stock-result control for each comparison adapter entry."""
import re

# An internal helper can have a different type from any Rust item. Observe
# such a change at the original operation that owns its result and effects.
def inject(build, count):
    main = build/'main.rs'
    adapted = build/'adapted.rs'
    unit = build.name
    setup = '''
fn dt_restore() -> bool {
    static RESTORE:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    *RESTORE.get_or_init(||std::env::var_os("DT_RESTORE").is_some())
}
fn dt_witness() {
    static ONCE:std::sync::Once=std::sync::Once::new();
    ONCE.call_once(||eprintln!("restored stock"));
}
'''
    main.write_text(main.read_text()+setup)
    if unit=='shrink':
        # run! starts each trial with an independent World, including the
        # predicate, the observer, the event trace and the driver's RNG.
        source=main.read_text().replace('assert_eq!(ranges,adapted::ranges(&case.events));','''
            let actual=adapted::ranges(&case.events);
            let ranges_k=if dt_restore() && SKIP.get()==Some(&0) {
                dt_witness();original::ranges(&case.events)
            } else {actual};
            assert_eq!(ranges,ranges_k);''')
        source=source.replace('let got=run!(adapted,mode,case,seed);','''
            let actual=run!(adapted,mode,case,seed);
            let got=if dt_restore() && SKIP.get()!=Some(&0) {
                dt_witness();run!(original,mode,case,seed)
            } else {actual};''')
        main.write_text(source)
        return
    if unit=='batch':
        # The worker claim can fail before the collector sees a value.
        # Complete the trial using Rust tickets and compare the full stock
        # batch, including the trace, after the affected job has finished.
        source=adapted.read_text()
        source=source.replace('    slots.into_iter()', '''
    if crate::dt_restore() && crate::SKIP.get()==Some(&6) {
        drop(_scope);
        return (0..plan[1] as usize).map(execute).collect()
    }
    slots.into_iter()''')
        source=source.replace('assert!(dt_ffi::dt_batch_range(plan,n as u64,index as u64,&mut bounds).unwrap());', '''
    let ok=dt_ffi::dt_batch_range(plan,n as u64,index as u64,&mut bounds).unwrap();
    if crate::dt_restore() && crate::SKIP.get()==Some(&5) {
        let start=plan[0] as usize * index;
        return start..n.min(start+plan[0] as usize)
    }
    assert!(ok);''')
        adapted.write_text(source)
    if unit=='record':
        main.write_text(main.read_text().replace(
            'let got=dt_encode(&scripts,&prepared,&observations,digest).unwrap();','''
    let actual=dt_encode(&scripts,&prepared,&observations,digest);
    let got=if dt_restore() {
        dt_witness();stock(&scripts,&prepared,&observations,digest)
    } else {actual}.unwrap();'''))
        return

    source=adapted.read_text()
    covered=set()
    def wrap(name, indices, stock, save='()'):
        nonlocal source
        match=re.search(r'\bfn '+name+r'\b[^{]*\{',source)
        assert match, name
        begin=match.end()
        depth=1
        for brace in re.finditer(r'[{}]',source[begin:]):
            depth+=1 if brace[0]=='{' else -1
            if depth==0:
                end=begin+brace.start()
                break
        assert depth==0
        covered.update(indices)
        options='|'.join(map(str,indices))
        source=source[:begin]+f'''
        let before=(crate::dt_restore() && matches!(crate::SKIP.get().copied(),Some({options}))).then(|| {save});
        let actual=(||{{{source[begin:end]}}})();
        if let Some(_saved)=before {{
            crate::dt_witness();
            {stock}
        }} else {{actual}}
        '''+source[end:]

    if unit=='compare':
        wrap('seed_of',[0],'crate::original::seed_of(name)')
        wrap('strip_lifted_component_lines',[1],'crate::original::strip_lifted_component_lines(_saved)','lines.clone()')
        wrap('chunks',[2],'crate::original::chunks(lines)')
        wrap('omitted_at',[3],'crate::original::omitted_at(lines,at)')
        wrap('compare',[4,5],'crate::original::compare(_saved.0,_saved.1)','(rust.clone(),lean_raw.clone())')
    elif unit=='property_corpus':
        wrap('companion',[0],'''(!checking || file.components().any(|c|c.as_os_str()=="corpus"))
             .then(||file.with_extension("test.contract"))''')
        wrap('cases',[1,2],'crate::drain();crate::original::cases(file,name,source)')
        wrap('check',[1,3],'crate::drain();crate::original::check(case,observation,announce)')
        wrap('directive',[4],'''crate::original::directive(source,if refused {"refused"} else {"false"})
            .into_iter().map(|word|{
                let at=source.find(&word).unwrap();
                (at as u64)<<32 | (at+word.len()) as u64
            }).collect()''')
    elif unit=='gate':
        wrap('mode',[0],'crate::original::mode(args)')
        wrap('programs',[1],'crate::original::PROGRAMS.iter().map(|p|p.to_string()).collect()')
        wrap('hash',[2],'crate::original::hash(bytes)')
        wrap('digest',[3],'''let mut out=crate::original::hash(bytes).into_bytes();
            if newline {out.push(10);} out''')
        wrap('order',[4],'''let mut ids=(0..files.len() as u32).collect::<Vec<_>>();
            ids.sort_by_key(|&i|&files[i as usize]);ids''')
        wrap('frame',[5],'''out.truncate(_saved);
            out.extend((name.len() as u64).to_le_bytes());
            out.extend(name.as_bytes());out.push(bytes.is_some() as u8);
            if let Some(data)=bytes {out.extend((data.len() as u64).to_le_bytes());out.extend(data);}''','out.len()')
        # A nonfinal piece returns status zero. Alter the completed chaining
        # words and partial block, then observe the enclosing digest.
        probe=main.read_text()
        start=probe.index('pub fn dt_gate_piece(')
        stop=probe.index('return Ok(0);',start)
        probe=probe[:stop]+'''if !last {
                    words[0]^=1;
                    pending[0]^=1;
                    return Ok(answer);
                }
                '''+probe[stop:]
        main.write_text(probe)
        wrap('inputs',[6,12,14,15],'crate::original::inputs()')
        wrap('streamed',[11,14,15],'''let mut out=crate::original::hash(bytes).into_bytes();
            if newline {out.push(10);} out''')
        wrap('header',[12],'''let mut out=(name.len() as u64).to_le_bytes().to_vec();
            out.extend(name.as_bytes());out.push(present as u8);
            if present {out.extend(size.to_le_bytes());} out''')
        wrap('same',[13],'left==right')
        wrap('check_checksum',[7],'crate::original::check_checksum(path,bytes)')
        wrap('write_record',[8,9],'crate::original::write_record(path,bytes)')
        wrap('verify_derivation',[8,10],'crate::original::verify_derivation(path,derived)')
    elif unit=='batch':
        wrap('dt_label',[0],'if program {format!("p{index}")} else {format!("{tag}-{index}")}')
        wrap('check',[1,2,3,4,5,6],'crate::trace();crate::original::check(_saved,batch,tag)','cases.clone()')
    elif unit=='corpus':
        wrap('corpus',[0],'crate::original::corpus(dirs)')
        wrap('dt_sorted_files',[1],'''let mut ids=(0..files.len() as u32).collect::<Vec<_>>();
            ids.sort_by_key(|&i|&files[i as usize]);ids''')
        wrap('dt_name',[2],'''match kind {
            1=>format!("{name} (stored)"),2=>format!("{name} (prerendered)"),
            3=>format!("{name}: explored"),_=>unreachable!()
        }''')
        wrap('expectations_on',[3],'crate::original::expectations_on(s,plan,rust)')
        wrap('collect',[4,9],'out.truncate(_saved);crate::original::collect(path,out)','out.len()')
        wrap('stored_variant',[5],'crate::original::stored_variant(s)')
        wrap('stored_variants',[6],'crate::original::stored_variants(_saved)','cases.clone()')
        wrap('prerendered_variants',[7],'crate::original::prerendered_variants(_saved)','cases.clone()')
        wrap('explore',[8],'crate::original::explore(name,source,path)')
    assert covered==set(range(count)), (unit,covered,count)
    adapted.write_text(source)
