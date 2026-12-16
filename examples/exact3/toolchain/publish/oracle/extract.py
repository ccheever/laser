"""Lift the pinned predicates. Keep arm patterns and guards, replacing effects with tags."""
import re

def extract(src):
    def body(text,name):
        start=text.index('fn '+name+'(')
        return text[start:text.index('\n}',start)+2]+'\n'
    def read(n):return (src/(n+'.rs')).read_text()
    p=read('publish')
    ledger=read('ledger')
    floor=read('trust_ledger')
    q=read('qualification')
    s=body(p,'refusal')+body(p,'io')+body(p,'parse_positive_canonical_u64')+body(p,'parse_freshness')
    s+=body(ledger[ledger.index('fn next_sequence(sequence:'):],'next_sequence')+body(read('backup'),'domain_channel_sha256')+body(q,'hex')
    s+=q[q.index('#[derive(Clone, Copy'):q.index('#[derive(Deserialize)]')]
    s+=q[q.index('#[derive(Deserialize)]\nstruct Command'):q.index('fn hex(')]
    s+=q[q.index('#[derive(Deserialize)]\nstruct Hourly'):q.index('#[derive(Deserialize)]\nstruct Command')]
    s+=q[q.index('#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize)]'):q.index('/// Independent manifest')].replace('pub(super) ','')
    s+=q[q.index('impl Hourly {'):q.index('#[derive(Debug)]')]
    s+='fn execution(row:&Command)->bool {\n'+q[q.index('                let execution_ok ='):q.index('                    && row.units.iter()')]+'}\n'
    s+='fn floor(prev:&OriginCheckpoint,next:&OriginCheckpoint)->Result<()>{\n'
    s+=floor[floor.index('            if prev.domain != next.domain'):floor.index('\n        }\n        let bytes = sign_signer_floor')]+'\nOk(())\n}\n'
    # Preserve the original syntax, ordering, guards and withdrawal expression.
    arms=body(p,'run_args')
    patterns=re.findall(r'\n        (\[[^\]]+\](?:\s+if [^=]*?(?:==|!=|<=).*?)?)\s*=>',arms,re.S)
    assert len(patterns)==10
    assert arms.count('(pack != "--withdraw").then(')==2
    s+='#[allow(unused_variables)]\nfn action(args:&[String])->u32 {\nmatch args {\n'
    results=['1','2','3','4','5','6+pack.len() as u32','8','9','10+u32::from(!(pack != "--withdraw"))','12+u32::from(!(pack != "--withdraw"))']
    s+=''.join(a+' => '+b+',\n' for a,b in zip(patterns,results))+'_=>0}}\n'
    s+='fn line(bytes:&[u8])->Option<usize>{let invalid=||();\n'
    i=ledger.index('        for line in bytes.split_inclusive')
    j=ledger.index('            let head = verify_head',i)
    s+='(move || -> std::result::Result<usize,()> {\n'+ledger[i:j]+'return Ok(line.len()+1);}\nErr(())})().ok()}\n'
    s+='fn accept(heads:&[Head],head:Head)->bool { !('
    i=ledger.index('if head.sequence')+3
    s+=ledger[i:ledger.index('\n            {',i)]+')}\n'
    text=read('origin')
    i=text.index('let name = format!(".publish-')
    s+='fn stage(id:[u8;16])->String {'+text[i:text.index(';',i)+1]+'name}\n'
    windows=read('publish_main')
    reason=re.search(r'"(Publish toolchain releases [^"]+)"',windows)[0]
    code=re.search(r'std::process::exit\((\d+)\)',windows)[1]
    assert 'std::process::exit('+code+')' in body(p,'main')
    s+='const UNSUPPORTED:&str='+reason+';\nconst EXIT:u32='+code+';\n'
    assert body(p,'prepare_trust_bridge').count('let bridge_now = now.max(head.signed_at);')==1
    s+='fn clock(now:u64,signed_at:u64)->u64{now.max(signed_at)}\n'
    return s+receipt_source(src)+backup_source(src)

def receipt_source(src):
    backup=(src/'backup.rs').read_text()
    count=backup[backup.index('const TRUST_RECEIPT_BYTES:'):backup.index('const TRUST_BACKUP_ACK_PREFIX:')]
    i=backup.index('        let invalid =',backup.index('    fn trust_covered('))
    j=backup.index('        let raw_receipt =',i)
    k=backup.index('        let receipt: [u8; TRUST_RECEIPT_BYTES]',j)
    end=backup.index('\n    }',k)
    body=backup[i:j]+backup[k:end]
    state='(signer.trust_ledger.floor(), signer.trust_ledger.raw_bytes())'
    assert body.count(state)==1
    body=body.replace(state,'(saved,raw)')
    i=backup.index('            let mut tr = [0u8; TRUST_RECEIPT_BYTES]')
    j=backup.index('            Some(tr)',i)
    return count+'''use exact_toolchain::digest;
fn receipt(floor:&OriginCheckpoint,trust_bytes:&[u8])->[u8;TRUST_RECEIPT_BYTES]{
    let trust_hash=digest(trust_bytes);
'''+backup[i:j]+'''tr}
fn covered(raw_receipt:Vec<u8>,saved:Option<&OriginCheckpoint>,raw:Option<&[u8]>)->Result<bool>{
'''+body+'\n}\n'

def stage_sources(src,oracle,work):
    # Only replace OS imports. Both versions still choose their own effects.
    prefix='''use super::host::*;
use exact_toolchain::{Refusal,Result,release::signature_hex};
use rustix::{fs::{FileType,AtFlags,Mode,OFlags},io::Errno};
use std::{io::Write,path::Path};
use crate::{xtc,driver as xtc_publish};
'''
    for name,p in [('stock',src/'origin.rs'),('port',oracle/'origin_driver.rs')]:
        s=p.read_text()
        s=s[s.index('pub(super) enum Held'):]
        (work/(name+'_stage.rs')).write_text(prefix+s.replace('crate::xtc_publish::','xtc_publish::'))

    # Only the extra control executable path uses these call-site edits.
    text=(work/'port_stage.rs').read_text()
    for label,call,skip,wrong in [
        ('step','xtc::xtc_publish_stage(action, event, job[1], value, job).unwrap()','0','answer ^ 1'),
        ('name','xtc::xtc_publish_name(&id, &mut name).unwrap()','true','{name[0] ^= 1; answer}'),
        ('text','xtc::xtc_stage_text(tag, &mut bytes).unwrap()','7','{bytes[0] ^= 1; answer}'),
    ]:
        assert text.count(call)==1,call
        branch='match std::env::var("XTC_STAGE_CONTROL").unwrap().as_str() {'
        branch+='"skip-'+label+'" => '+skip+', "replace-'+label+'" => { let answer='+call+'; '+wrong+' }, _ => '+call+' }'
        text=text.replace(call,branch)
    (work/'fault_stage.rs').write_text(text)

def backup_source(src):
    # Preserve both receipt formats and the exact diagnostics. Only
    # metadata, reads, observations and the two input fields are supplied.
    b=(src/'backup.rs').read_text()
    constants=b[b.index('const RECEIPT_BYTES:'):b.index('const TRUST_RECEIPT_BYTES:')]
    constants+=b[b.index('const TRUST_BACKUP_ACK_PREFIX:'):b.index('fn domain_channel_sha256')]
    i=b.index('        let mut receipt = [0; RECEIPT_BYTES];')
    j=b.index('        let trust_receipt = if',i)
    writer=b[i:j]
    left=b.index('            ledger.bytes().is_empty()')
    start=b.index('            let receipt = read(',left)
    end=b.index('            if receipt.len() == 128',start)
    stop=b.index('        let trust_covered =',end)
    k=b.index('            let expected_ack = format!')
    cut=b.index('            if !confirmed',k)
    return constants+'''
struct SavedRow { signature:String }
struct SavedLedger<'a> { bytes:&'a [u8], heads:&'a [SavedRow] }
impl SavedLedger<'_> {fn bytes(&self)->&[u8]{self.bytes}}
fn ledger_receipt(ledger:&[u8])->[u8;RECEIPT_BYTES] {
    let observe=|_:&str,_:&str,n:usize| assert_eq!(n,ledger.len());
'''+writer+'''    receipt
}
fn backed(event:u32, ledger:SavedLedger, input:&[u8], mut observe:impl FnMut(&str,&str,usize))->Result<bool>{
    let ledger_covered=if event==0 {
'''+b[left:start]+'''
            if event==1 { return Err(invalid()); }
            let receipt=input.to_vec();
'''+b[end:stop]+'''    Ok(ledger_covered)
}
fn ack(stdout_buf:&[u8],trust_hash:&str,truncated:bool)->bool {
    let truncated=truncated || stdout_buf.len()>TRUST_BACKUP_STDOUT_LIMIT;
'''+b[k:cut]+'''    confirmed
}
'''
