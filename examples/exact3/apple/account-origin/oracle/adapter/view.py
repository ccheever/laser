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
    return text
