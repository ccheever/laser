from itertools import product as p
ledger='powercut/ledger.rs'
guest='powercut/guest.rs'
b=[False,True]
top=2**64-1
# Run the powercut binary's original test modules as library tests too.
# Standalone integration has no powercut feature enabled by default.
change('src/lib.rs','mod pool;', '''mod pool;
#[cfg(test)]
extern crate self as exact_store_file_host;
#[cfg(test)]
#[allow(dead_code)]
#[path = "../powercut/guest.rs"]
mod powercut_guest;''')
orig=extract(ledger,'fn parse_edit(', '\n#[cfg(test)]')
edit=extract(ledger,'pub(crate) struct Edit', 'impl Edit')
args='state,symbol,fields[i],number'
adapter=(oracle/'adapter/edit.rs').read_text()+'\n'
wrap='''pub fn read(raw:&[u8])->Option<(u32,Option<(usize,u64)>)>{
    let e=parse_edit(std::str::from_utf8(raw).ok()?)?;
    Some((e.key,e.value))
}'''
support.append('mod orig {'+edit+orig+wrap+'}')
byte_adapter=adapter.replace('text:&str','text:&[u8]').replace('text.bytes()','text.iter().copied()')
support.append('mod port {'+edit+byte_adapter.replace('CALL','crate::fh_calls::fh_edit_step('+args+')')
               +wrap.replace('std::str::from_utf8(raw).ok()?','raw')+'}')
# A decimal transition uses Rust's integer parser for all three bounds.
transition='''if state==9 {return if symbol==256 {10} else {12};}
    match (state,symbol) {
        (8,256)=>return 11,(3,45)=>return 9,(2|5,58)|(0|3|6,43)=>return state as u64+1,
        (_,48..=57)=>(), _=>return 12,
    }
    let digits=format!("{}{}",value,char::from_u32(symbol).unwrap());
    let parsed=match state/3 {
        0=>digits.parse::<u32>().ok().map(u64::from),
        1=>digits.parse::<usize>().ok().filter(|&n|n<=8192).map(|n| n as u64),
        _=>digits.parse::<u64>().ok(),
    };
    match parsed {None=>12,Some(n) if number=>n,Some(_)=>(state/3*3+2) as u64}'''
samples=list(p(range(10),[0,43,45,47,48,49,57,58,59,255,256],[0],b))
for state,n in [(2,2**32-1),(5,8192),(8,top)]:
    samples.extend(p([state],range(48,58),[n//10-1,n//10,n//10+1],b))
case('fh_edit_step',ledger,orig,args,samples,answer=transition,replace=adapter,
    generated='''let state=(i%10) as u32;let symbol=(i%257) as u32;let value=seed;let number=i%3==0;
        if omit.is_empty(){
            let key=seed as u32;
            let mut raw=match i%13 {
                0=>format!("{key}:-"),1=>format!("+{key}:+0:+{seed}"),
                2=>format!("0{key}:{}:{seed}",8191+seed%3),
                3=>format!("{}:1:0",4294967294+seed%3),
                4=>format!("{key}:42:{}",u64::MAX as u128+1),
                5=>format!("{key}:1:{}",u64::MAX),
                6=>format!("{key}::"),7=>String::new(),
                8=>format!("{}:-","0".repeat((seed%128) as usize)),
                9=>format!("{key}:-:0"),
                _=>format!("{key}:{}:{seed}",(seed>>24)%8193)
            }.into_bytes();
            if i%4==0 {raw.insert((seed as usize)%(raw.len()+1),(i/4) as u8);}
            assert_eq!(port::read(&raw),orig::read(&raw),"edit {raw:?}");
        }''')
findings=extract(ledger,'        if matched.is_some_and(|prefix| prefix >= self.promised)', '\n    }')
body=findings.replace('self.promised','promised').replace('self.destroyed','destroyed').replace('self.strict','strict').replace('self.epoch','recorded')
body=body.replace('self.actions[promised - 1].lost()', '"action"')
reference='''let matched=matched.then_some(prefix);
    let check=||{'''+body+'''};
    check().into_iter().map(|s|match s {"epoch-regressed"=>1,"lost-destroy"=>2,
        "lost-strict"=>4,"not-a-prefix"=>8,"action"=>16,_=>unreachable!()}).sum()'''
case('fh_ledger_findings',ledger,findings,'matched.is_some(),matched.unwrap_or_default() as u64,self.promised as u64,epoch,self.epoch,self.destroyed as u64,self.strict as u64',
     p(b,range(3),[1,2],[0,1],[0,1],range(3),range(3)),answer=reference,
     replace='''        let flags=CALL;
        let mut findings=Vec::new();
        if flags&1!=0 {findings.push("epoch-regressed");}
        if flags&2!=0 {findings.push("lost-destroy");}
        if flags&4!=0 {findings.push("lost-strict");}
        if flags&8!=0 {findings.push("not-a-prefix");}
        if flags&16!=0 {findings.push(self.actions[self.promised-1].lost());}
        findings''')
compare=extract(guest,'    match (reader, host) {','\n}')
case('fh_guest_compare',guest,compare,
     'reader.is_some(),host.is_ok(),host.as_ref().is_err_and(|(_,e)|damage(e)),reader.zip(host.as_ref().ok()).is_some_and(|(a,b)|a==b)',
     p(b,b,b,b),
     before='let reader=reader.then_some(true);let host=if host {Ok(equal)} else {Err(("read",damage))};let damage=|e|e;',
     answer='match {'+compare+'} {"reopen"=>0,"damage"=>1,"agree"=>2,_=>3}',
     replace='    match CALL {0=>"reopen",1=>"damage",2=>"agree",_=>"reader-disagreement"}')
