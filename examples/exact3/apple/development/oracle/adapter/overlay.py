"""Install K decisions at the listener's dependency calls, preserving test modules."""
def install(src,here):
    path=src/'lib.rs'
    s=path.read_text()
    def section(start,end,new):
        nonlocal s
        a=s.index(start)
        b=s.index(end,a)
        s=s[:a]+new+s[b:]
    section('pub fn plan_flags(', 'fn code_names_role(', (here/'flags.rs').read_text())
    s=s.replace('role: &str) -> bool','role: u32) -> bool')
    section('                if text\n','                    return true;', '                if ffi::dev_role(text.as_bytes(),role).unwrap() {\n')
    section('                let mut legacy = false;', '                let engine = s.engine()?;', (here/'lookup.rs').read_text())
    s=s.replace('if verdict.delivered() {','''let disposition=ffi::dev_disposition(verdict==Verdict::Accepted,verdict==Verdict::CommitRefused,verdict==Verdict::ReplyRefused).unwrap();
                if disposition!=0 {''').replace('if matches!(verdict, Verdict::CommitRefused | Verdict::ReplyRefused) {','if disposition>=2 {').replace('return Ok(if verdict == Verdict::ReplyRefused {','return Ok(if disposition==3 {')
    s=s.replace('if matches!(record, Record::SetToken { .. }) && !wire["set_token"]["publication"].is_null()', '''let publication=matches!(record,Record::SetToken{..}) && !wire["set_token"]["publication"].is_null();
        if ffi::dev_design(0,true,publication,false).unwrap()==1''')
    section('            #[cfg(not(exact_apple_canvas))]\n            if !cfg!(test)', '            l.selections = Some(table);','''            let drain=!cfg!(exact_apple_canvas) && (!cfg!(test) || !SKIP_DRAIN);
            let mut op=ffi::dev_design(1,true,true,drain).unwrap();
            #[cfg(not(exact_apple_canvas))]
            if op==2 {
                exact_apple_images::drain_input(session)?;
                op=ffi::dev_design(op,true,true,drain).unwrap();
            }
            assert_eq!(op,3);
            (&mut *session.cast::<Session>()).engine()?.engine.replace_design_plan(&bytes)?;
            assert_eq!(ffi::dev_design(op,true,true,drain).unwrap(),4);
''')
    path.write_text(s)
