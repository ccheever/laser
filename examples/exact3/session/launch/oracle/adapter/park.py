"""Project Instant and noncopyable payloads onto actor-owned queue slots."""


def queues(s,part,splice,replace):
    s=replace(s,'use std::collections::BTreeMap;','')
    s=replace(s,'drop(streams.insert(id, stream))','streams.attach(id, stream)')
    s=replace(s,'drop(streams.remove(&id))','streams.detach(id)')
    s=splice(s,'struct Waiting {',"/// The session's one thread",part('streams')+part('queue'))
    s=splice(s,'    let (mut waiting, mut streams','    let mut carrier_key','''    let origin=Instant::now();
    let mut waiting=Parked::<Waiting>::new(origin);
    let mut held=Parked::<Held>::new(origin);
    let (mut streams,mut closing)=(Streams::default(),None);
    let mut handles=handles::Handles::default();''')
    s=splice(s,'        let soonest = (waiting.iter()', '        let before =', '''        let soonest=waiting.first_due().into_iter()
            .chain(held.first_due()).chain(handles.deadline()).min();''')
    s=splice(s,'                    0 => waiting.push(Waiting {', '                    _ => {','''                    0 => waiting.push(seq,by.unwrap(),Waiting{host,until,tell}),''')
    s=splice(s,'                    held.push(Held {','                } else {','''                    held.push(seq,by,Held{result,tell});''')
    s=splice(s,'        for h in held.extract_if','        handles.wake', '''        let now=held.tick(now);
        let mut id=held.q.head;
        while id!=0 {
            let row=held.rows[(id-1) as usize];
            if k::ses_launch_release(quiet,row.due<=now).unwrap() {
                let h=held.take(id);
                let _=h.tell.send(reply(state.checkpoint(),row.seq,h.result));
            }
            id=row.next;
        }''')
    s=splice(s,'            waiting.retain_mut(|w| {','                let held = match &w.host', '''            let now=waiting.tick(now);
            waiting.scan(|row,w| {
                let busy=w.host.as_deref().and_then(|host|handles.blocked_host(host));
                match k::ses_launch_scan(row,busy.is_some(),moved,now).unwrap() {
                    0=>return true,
                    2=>{
                        let checkpoint=hosts.checkpoint(w.host.as_deref().unwrap());
                        let _=w.tell.send(reply(checkpoint,row.seq,Err(busy.unwrap())));
                        return false;
                    }
                    1=>{},
                    _=>unreachable!(),
                }''')
    s=replace(s,'if w.by <= now =>','if row.due <= now =>')
    return replace(s,'reply(checkpoint, w.seq, answer)','reply(checkpoint, row.seq, answer)')
