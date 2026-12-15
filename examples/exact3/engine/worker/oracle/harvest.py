"""Observe the original decisions at their mutex linearization points.
Numbers refer to lines of the pinned lib.rs. No changes to test sources.
"""
from pathlib import Path

def instrument(stock):
    lines = stock.splitlines()
    assert len(lines) == 754
    def insert(n, snippet):
        lines[n-1] += '\n' + snippet
    def sub(n, a, b):
        assert a in lines[n-1], (n, lines[n-1])
        lines[n-1] = lines[n-1].replace(a,b)
    n = lines.index('struct State<C> {') + 1
    insert(n, 'trace: Trace,')
    insert(310, 'trace: Trace::new(capacity, sample.is_some()),')
    insert(358, 's.log_step(&[18],39,item.0,0);')
    insert(361, 's.log_step(&[18],38,0,0);')
    insert(349, 's.log_step(&[18],37,0,0);')
    insert(430, 's.trace.write(&[30,result.is_err() as _,s.active.unwrap_or(0)]);')
    insert(433, 'for (n,_) in &queued { s.trace.write(&[31,*n]); }')
    insert(439, 's.log_step(&[32],0,notify as _,result.is_err() as _);')
    insert(469, 'let mut x=call_row(&call,&admission);')
    insert(470, 's.log_step(&x,32,0,0);')
    insert(473, 's.log_step(&x,17,0,0);')
    insert(496, 's.log_step(&x,20,0,0);')
    sub(503,'sample()', '{s.log_step(&x,33,0,0); let ms=sample();x[8]=1;x[9]=ms.to_bits();ms}')
    sub(503,'|_| Verdict::AppRefused','|_| {s.log_step(&x,16,0,0); Verdict::AppRefused}')
    sub(510,'return Ok(*seq);','let seq=*seq;s.log_step(&x,36,seq,0);return Ok(seq);')
    insert(517,'s.log_step(&x,35,sequence,0);')
    insert(164,'state.log_step(&[21],0,(!state.stopping) as _,0);')
    sub(171,'!s.stopping','let settled=!s.stopping')
    insert(178,';s.log_step(&[22],0,settled as _,0);settled')
    insert(347-1,'s.log_step(&[18],32,0,0);')
    insert(555,'s.log_step(&[17,u64::try_from(pending.len()).unwrap()],17,0,0);')
    insert(558,'s.log_step(&[17,u64::try_from(pending.len()).unwrap()],20,0,0);')
    for key, text in [
        ('let published = std::mem::take(&mut s.published);','s.log_step(&[23],0,u64::try_from(published.notifications.len()).unwrap(),published.revision_through);'),
        ('let revision = std::mem::replace(&mut s.published.revision, Ok(None));','s.log_step(&[24],0,0,0);'),
    ]:
        insert(next(i+1 for i,line in enumerate(lines) if line.strip()==key),text)
    for n,op,expr in [(196,28,'s.url.clone()'),(216,26,'std::mem::take(&mut s.published.work)'),(219,27,'std::mem::take(&mut s.published.cancelled)')]:
        lines[n-1]=f'let mut s=self.shared.state.lock().unwrap(); let result={expr}; s.log_step(&[{op}],0,0,0); result'
    lines[195]=lines[195].replace('let mut s','let s').replace('[28],0,0,0','[28],0,result.is_some() as _,0')
    insert(209, 'state.trace.write(&[25]);')
    for n in (652,664):
        lines[n-1]='{let mut s=self.mailbox.shared.state.lock().unwrap();s.stopping=true;s.log_step(&[29],0,0,0);}'
    n=next(i+1 for i,l in enumerate(lines) if 's.push(Call::Deliver' in l)
    insert(n,'s.log_step(&[17,u64::try_from(pending.len()).unwrap()+1],35,s.next,0);')
    insert(n+2,'s.log_step(&[17,u64::try_from(pending.len()).unwrap()],0,0,0);')
    sub(690,'if through','let take=if through')
    insert(700,';s.log_step(&[19],0,take.is_some() as _,take.unwrap_or(0));take')
    insert(719,'''let mut input=[20,match revision {Ok(None)=>0,Ok(Some(_))=>1,Err(_)=>2},u64::try_from(work.len()).unwrap(),u64::try_from(cancelled.len()).unwrap(),host_output as u64,
        match &notification {Some(Notification::Verdict{verdict,..})=>*verdict as u64,_=>0}];
        let note=match &notification {None=>0, Some(Notification::Opened{..})=>2,_=>1};
        if tests::quiet_delay(s.seed,notification.as_ref()){input[5]=0;}
        if tests::wake_on_acceptance(s.seed,notification.as_ref()){input[4]=1;}''')
    insert(747,'s.log_step(&input,0,notify as _,note);')
    return '\n'.join(lines) + '\n' + Path('oracle/observe.rs').read_text()
