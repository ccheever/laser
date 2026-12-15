"""Small edits at host operation boundaries that retain the Rust signature."""
from pathlib import Path
import shutil

def patch(dst):
    shutil.copyfile('oracle/adapter/session.rs',dst/'session_k.rs')
    with (dst/'lib.rs').open('a') as lib: lib.write('mod session_k;\n')
    p=dst/'worker.rs'
    s=p.read_text()
    a=s.index('Notification::Verdict { verdict, .. } => match verdict')
    b=s.index('Notification::Opened',a)
    s=s[:a]+'''Notification::Verdict { verdict, .. } => {
                    if crate::k::ai_notification(verdict as u32,cfg!(any(exact_mac_calls,exact_mac_modules))).unwrap(){
                        self.error=format!("worker turn {verdict:?}");
                    }
                }
                '''+s[b:]
    s=s.replace('match worker.post_reserving_slot(event) {','''let result=worker.post_reserving_slot(event);
        let count=crate::k::ai_signal((identities.len()-1) as u64,result.is_ok()).unwrap();
        identities.truncate(count as usize);
        match result {''').replace('identities.pop_back();','')
    for old,new in [
        ('scroll_observation(', 'crate::session_k::scroll('),
        ('f64::from(height).max(200.0)', 'crate::k::ai_height(f64::from(height)).unwrap()'),
        ('f64::from(viewport.height).max(200.0)', 'crate::k::ai_height(f64::from(viewport.height)).unwrap()'),
        ('(m.ready_cond && !m.closed).then_some', 'crate::k::ai_notify(m.ready_cond,m.closed).unwrap().then_some'),
        ('*sequence > published.revision_through', 'crate::k::ai_edit(*sequence,published.revision_through).unwrap()'),
        ('AxisOffer::MinContent => 0.,','AxisOffer::MinContent => f32::from_bits(crate::k::ai_measure(1,0).unwrap()),'),
        ('AxisOffer::Definite(w) => w,','AxisOffer::Definite(w) => f32::from_bits(crate::k::ai_measure(0,w.to_bits()).unwrap()),'),
        ('AxisOffer::MaxContent => f32::INFINITY,','AxisOffer::MaxContent => f32::from_bits(crate::k::ai_measure(2,0).unwrap()),'),
    ]:
        assert old in s,old
        s=s.replace(old,new)
    p.write_text(s)
    p=dst/'captured.rs'
    s=p.read_text().replace('exact_engine_api::scroll_observation(', 'crate::session_k::scroll(')
    a=s.index('    if bytes.is_null() || len == 0')
    b=s.index('    #[allow(unused_mut)]',a)
    s=s[:a]+'''    match crate::k::ai_plan(!bytes.is_null(),len as u64,measure.is_some()).unwrap() {
        1=>return Err("empty plan; embed a compiled plan".into()),
        2=>return Err("missing text measurer; supply the platform callback".into()),
        0=>{},
        _=>unreachable!()
    }
    let measure=measure.unwrap();
'''+s[b:]
    s=s.replace('if bytes.is_null() || len == 0 {','if crate::k::ai_plan(!bytes.is_null(), len as u64, true).unwrap()==1 {')
    a=s.index('        if current.construction.session != shown.construction.session')
    b=s.index('        let target = *target;',a)
    s=s[:a]+'''        let check=|bytes:&[u8],offset:u32| crate::k::ai_field(
            current.construction.session,shown.construction.session,current==shown,bytes,offset
        ).unwrap();
        match check(&[],0) {
            -1=>return Err("field completion WrongSession; use the issuing session".into()),
            -2=>return Err("field completion StaleGeneration; use the issuing construction".into()),
            _=>{}
        }
        let text=read(bytes,len)?;
        let value_count=match check(text.as_bytes(),offset) {
            -4=>return Err("field completion offset must separate the starting and settled UTF-8 values".into()),
            n=>u32::try_from(n).map_err(|_| "field value exceeds the observation arena; report a smaller editor value")?,
        };
'''+s[b:]
    p.write_text(s)
