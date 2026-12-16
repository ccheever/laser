from pathlib import Path


def replace(src, old, new):
    assert src.count(old)==1, old
    return src.replace(old,new)


def overlay(s,splice):
    def part(name):
        return Path('oracle/adapter/'+name+'.rs').read_text()

    s=splice(s,'pub fn resolved(scene:', '/// FNV-1a',part('resolved'))
    s=splice(s,'    const BASIS:', '\n}\n\npub enum Started',"""    let mut parts = bytes.chunks(u32::MAX as usize);
    let start = k::ses_launch_digest(from, parts.next().unwrap_or_default()).unwrap();
    parts.fold(start, |h, chunk| k::ses_launch_extend(h, chunk).unwrap())""")
    s=splice(s,'    let dir = digest(0, dir.as_os_str()', '\n}\n\n/// An engine maker','''    let hash = digest(0,dir.as_os_str().as_encoded_bytes());
    let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH);
    let negative = now.is_err();
    let d = now.unwrap_or_else(|e| e.duration());
    k::ses_launch_mint(hash,std::process::id(),negative,d.as_secs(),d.subsec_nanos()).unwrap()''')
    s=replace(s,'(digest(0, app.as_os_str().as_encoded_bytes()) >> 1) | 1',
              'k::ses_launch_finish_id(digest(0,app.as_os_str().as_encoded_bytes())).unwrap()')
    s=splice(s,'pub fn copy_app(', "/// An engine's resolved scene",part('walk'))
    s=splice(s,'    let at = |e| format!("{}: {e}", dir.display());','    let (calls, inbox)',part('begin'))
    s=splice(s,'fn claim(path:', '/// The actor\'s end',part('claim'))
    s=splice(s,'        let (seq, op) = match serde_json::', '        let op = op.map_err',part('line'))
    s=splice(s,'pub fn close(dir:', '/// What a run on a session', part('client'))
    s=replace(s,'const CLOSE_WRITE_BOUND: Duration = Duration::from_millis(250);','')
    s=replace(s,'''        if self.tell.send(reply).is_err() {
            return;
        }''','''        let duration=k::ses_launch_flush(self.tell.send(reply).is_ok()).unwrap();
        if duration==0 { return; }
        let write_bound=Duration::from_millis(duration);''')
    s=s.replace('CLOSE_WRITE_BOUND','write_bound')
    s=replace(s,'if result == Err(Woke::Timeout) {','if k::ses_launch_shutdown(result == Err(Woke::Timeout)).unwrap() {')
    s=replace(s,'''                if host.is_none() && state.calling() {
                    let by = Instant::now() + HOLD;''','''                let hold=k::ses_launch_hold(host.is_some(),state.calling()).unwrap();
                if hold!=0 {
                    let by = Instant::now() + Duration::from_millis(hold);''')
    s=replace(s,'''                let by =
                    (within_ms <= api::LONGEST_WAIT_MS).then(|| Instant::now().checked_add(bound));''',
              '                let by=Instant::now().checked_add(bound);')
    s=replace(s,'''                match by.flatten() {
                    _ if unheld.is_some() => {''','''                match k::ses_launch_wait(unheld.is_none(),within_ms,by.is_some()).unwrap() {
                    1 => {''')
    s=replace(s,'Some(by) => waiting.push(Waiting {','0 => waiting.push(Waiting {')
    s=replace(s,'''                        until,
                        by,
                        tell,
                    }),
                    None => {''','''                        until,
                        by:by.unwrap(),
                        tell,
                    }),
                    _ => {''')
    s=splice(s,'    handles.join();','\n}\n\nfn carry(',part('drain'))
    s=replace(s,'''        if let Some((close, reply)) = closing {
            let _ = std::fs::remove_dir(&dir);
            close.answer(reply);
        }''','''        let mut closing=closing;
        let mut step=12;
        loop {
            step=k::ses_launch_drain(step,closing.is_some()).unwrap();
            match step {
                0=>break,
                13=>{let _=std::fs::remove_dir(&dir);},
                14=>{
                    let (close,reply)=closing.take().unwrap();
                    close.answer(reply);
                }
                _=>unreachable!(),
            }
        }''')
    s=splice(s,'                let capability = (asked.epoch, asked.ticket);','                *key += 1;',part('ask'))
    start=s.index('        match msg {',s.index('fn serve<'))
    s=s[:start]+part('route')+s[start:]
    for old,slot in [('                let app = state.app.as_deref();',12),
                     ('                let owner = hosts.owner();',14),
                     ('                handles.wait(seq, handle,',16),
                     ('                let bound = Duration::from_millis(within_ms);',17),
                     ('                    handles.list().map(api::Answer::Handles),',15)]:
        pos=s.index(old,start)
        brace=s.rindex('=> {',start,pos)
        s=s[:brace]+f'if route=={slot} '+s[brace:]
    s=replace(s,'if handles.blocked(&op).is_some() =>','if route==13 =>')
    from .park import queues
    return queues(s,part,splice,replace)
