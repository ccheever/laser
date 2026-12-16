"""Observe the Rust decisions in a second stock run, after the pristine run."""
from pathlib import Path
from collections import defaultdict
import re

ledger=Path('oracle/cases.tsv')

def cases(package):
    for path in ['src/kept_answers_tests.rs','tests/support/pages.rs',
                 'tests/ibex_app_calls.rs','tests/local_modules.rs',
                 'tests/pages_engine.rs','tests/surface_messages.rs']:
        for name in re.findall(r'#\[test\]\s+fn (\w+)\(',(package/path).read_text()):
            yield ('kept_answers_tests::' if path.startswith('src') else '')+name

def instrument(package):
    data=package/'src/data.rs'
    code=data.read_text()
    def observe(signature, before, after):
        nonlocal code
        assert code.count(signature)==1
        a=code.index(' {',code.index(signature))+2
        b=code.index('\n    }',a)
        code=code[:a]+before+'\n        let answer=(||{'+code[a:b]+'\n        })();\n'+after+'\n        answer'+code[b:]
    observe('fn check_reply_admitted_data(', '', '''
        let construction=self.reply_epoch.as_ref().and_then(|epoch|{
            let c=exact_engine_api::Construction{
                session:cap.info.session,generation:cap.info.generation,stamp:cap.stamp,
            };
            epoch.check_construction(self.view.scene.session(),&c,|_|true).err()
        });
        capture(format!("admit {} {} {} {} {} {} {} {} {}",
            self.view.scene.session(),cap.info.session,self.session.is_some(),self.reply_epoch.is_some(),
            construction.unwrap_or(Verdict::Accepted) as u32,
            self.session.as_ref().map_or(TicketState::Unknown,|s|s.work_state(cap.record)) as u32,
            cap.info.owner,cap.info.ticket,answer.err().unwrap_or(Verdict::Accepted) as u32));''')
    observe('pub fn set_surface_record(&mut self, name:', '''
        let mut reads=0;
        let mut valid=0;
        let mut update=0;''','''
        capture(format!("surface {} {} {} {} {} {}",json.is_some(),json.map_or(0,str::len),reads,valid,update,answer as u32));''')
    for old,new in [
        ('if !exact_core_plan::host_facts::plan_reads_surface(self.plan.as_ref(), name) {',
         'reads=if exact_core_plan::host_facts::plan_reads_surface(self.plan.as_ref(), name){1}else{2}; if reads==2 {'),
        ('if !exact_core_plan::host_facts::validate_surface_record(self.plan.as_ref(), name, text)',
         'valid=if exact_core_plan::host_facts::validate_surface_record(self.plan.as_ref(), name, text){1}else{2}; if valid==2'),
        ('self.update_host_facts(|facts| match json {','update=if json.is_some(){42}else{43}; self.update_host_facts(|facts| match json {'),
        ('.map_or_else(exact_core_plan::WorkEvents::default, |s| s.work_events())',
         '.map_or_else(||{capture("events false false".into());Default::default()}, |s| {capture("events true true".into());s.work_events()})')]:
        assert code.count(old)==1,old
        code=code.replace(old,new)
    observe('pub fn take_surface_messages(', 'let before=self.window.surface_messages.clone();','''
        assert_eq!(before,answer);
        capture(format!("drain {} {} {}",before.len(),answer.len(),self.window.surface_messages.len()));''')
    observe('pub fn pop_surface_message(', 'let before=self.window.surface_messages.clone();','''
        assert_eq!(before.first(),answer.as_ref());
        capture(format!("pop {} {} {}",before.len(),answer.is_some() as u32,self.window.surface_messages.len()));''')
    # Record which original match arm handled each actual reply.
    for pattern,value in [
        ('(true, Reply::Response { status: 304, .. })','"reply true 0 304 0 false 51"'),
        ('(true, Reply::Response { status, body, .. }) if (200..300).contains(&status)','"reply true 0 {} 0 false 50",status'),
        ('(true, Reply::Response { status, .. })','"reply true 0 {} 0 false 52",status'),
        ('(false, Reply::Called(Err(error)))','"reply false 2 0 0 false 57"'),
        ('(false, Reply::Called(Ok(bytes)))','"reply false 2 0 0 true 58"')]:
        arm=pattern+' => {'
        assert code.count(arm)==1
        code=code.replace(arm,arm+'capture(format!('+value+'));')
    failure='Err(WorkFailure::new(code, &message, ""))'
    assert code.count(failure)==1
    code=code.replace(failure,'''capture(format!("reply true 1 0 {} false {}",kind as u32,
            match code{"offline"=>53,"timeout"=>54,"refused"=>55,"error"=>56,_=>unreachable!()}));
            '''+failure)
    data.write_text(code+'''
fn capture(row:String) {
    use std::io::Write;
    let case=std::thread::current();
    let line=format!("{} {}\\n",case.name().unwrap_or("-"),row);
    let mut file=std::fs::OpenOptions::new().create(true).append(true)
        .open(std::env::var_os("CE_CAPTURE").unwrap()).unwrap();
    file.write_all(line.as_bytes()).unwrap();
}
''')

def read(path,package):
    names=sorted(cases(package))
    rows=defaultdict(list)
    for line in path.read_text().splitlines():
        case,record=line.split(' ',1)
        if case in names: rows[case].append(record)
    assert set(rows)==set(names),set(names)-set(rows)
    return ''.join(f'{name}\t{row}\n' for name in names for row in rows[name])

def tests(report):
    rows=defaultdict(list)
    for line in ledger.read_text().splitlines():
        case,record=line.split('\t')
        rows[case].append(record)
    report['captured']={name:len(seq) for name,seq in rows.items()}
    code=[]
    for i,seq in enumerate(rows.values()):
        code.append(f'pub fn test_ce_data_case_{i}() -> bool:')
        for row in seq:
            kind,*args=row.split()
            if kind=='events':
                expr=f'ce_work_events(data: true,session: {args[0]})!={args[1]}'
            elif kind=='admit':
                names=['current','supplied','session','epoch','construction','state','owner','ticket']
                actual=','.join(f'{name}: {v}' for name,v in zip(names,args))
                expr=f'ce_check_reply_admitted(data: true,{actual})!={args[-1]}'
            elif kind=='reply':
                http,tag,status,failure,ok,expected=args
                expr=f'ce_deliver_reply(data: true,http: {http},tag: {tag},status: {status},failure: {failure},ok: {ok})!={expected}'
            elif kind=='surface':
                present,size,reads,valid,update,v=args
                expect=update if update!='0' else v
                expr=f'ce_set_surface_record(data: true,present: {present},bytes: {size},reads: {reads},valid: {valid})!={expect}'
            else:
                assert kind in ('pop','drain')
                n,got,left=args
                pop=str(kind=='pop').lower()
                expr=f'not ce_data_observed_queue(count: {n},pop: {pop},got: {got},left: {left})'
            code.append(f'\tif {expr}: return false')
        code.append('\treturn true\n')
    return Path('oracle/observed.lsrk').read_text()+'\n'+'\n'.join(code)+'\n'
