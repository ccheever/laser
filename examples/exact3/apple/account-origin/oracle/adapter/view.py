def adapt(text):
    text=text.replace('accepted: &[Verdict]', 'route: u32')
    text=text.replace('accepted\n                .contains(&verdict)', '''crate::k::ao_verdict(route,match verdict {
                Verdict::Accepted=>0,Verdict::Queued=>1,Verdict::Idle=>2,Verdict::Dropped=>3,_=>4
            }).unwrap()''')
    for route,verdicts in [(2,'Verdict::Accepted, Verdict::Idle, Verdict::Dropped'),(3,'Verdict::Accepted, Verdict::Idle')]:
        text=text.replace('let accepted = ['+verdicts+'];',f'let route = {route};')
    text=text.replace('&accepted)', 'route)').replace('&[Verdict::Accepted]','0').replace('&[Verdict::Queued]','1')
    text=text.replace('now() - start.unwrap_or(0.)','crate::k::ao_base(now(),start.unwrap_or(0.)).unwrap()')
    text=text.replace('now() - base','crate::k::ao_base(now(),base).unwrap()')
    text=text.replace('v.base + due','crate::k::ao_due(v.base,due).unwrap()')
    text=text.replace('let wait = (when - now).max(0.);','')
    text=text.replace('tolerance.max(wait / 10.)','crate::k::ao_leeway(when,now,tolerance).unwrap()')
    text=text.replace('now - v.base','crate::k::ao_base(now,v.base).unwrap()')
    text=text.replace('if !due.flatten().is_some_and(|due| due <= cutoff)', '''let due=due.flatten();
    if !crate::k::ao_wake(due.is_some(),due.unwrap_or_default(),cutoff).unwrap()''')
    from pathlib import Path
    text=text.replace('    error: String,','    pending: [u32;1],\n    error: String,').replace('            error: String::new(),','            pending:[0], error: String::new(),')
    for name in ['self','v']:
        text=text.replace(name+'.error = error;', 'if crate::k::ao_message(&mut '+name+'.pending,false).unwrap()==1 { '+name+'.error=error; }')
    text=text.replace('v.output = std::mem::take(&mut v.error);','v.output = if crate::k::ao_message(&mut v.pending,true).unwrap()==1 {std::mem::take(&mut v.error)} else {String::new()};')
    text=text.replace('self.prune();\n        if ran {','let action=crate::k::ao_after(2,ran).unwrap(); if action&1!=0 { self.prune(); } if action&2!=0 {')
    text=text.replace('if ran {\n        v.origin()', 'if crate::k::ao_after(3,ran).unwrap()&2!=0 {\n        v.origin()')
    text=text.replace('posted && v.run()', 'crate::k::ao_after(1,posted).unwrap()==4 && v.run()')
    text=text.replace('std::str::from_utf8(bytes).map_err(|e| format!("{e}; supply UTF-8"))','view_text(bytes)')
    return text+Path(__file__).with_name('utf8.rs').read_text().replace('pub fn view_text','fn view_text')
