"""Install the publisher adapter only in the scratch test workspace."""
from pathlib import Path
import re,shutil

def install_publish(base,replace):
    src=base/'src'
    shutil.copyfile(Path(__file__).with_name('driver.rs'),src/'xtc_publish.rs')
    # The publisher is a second crate, sharing the one instrumented library.
    lib=src/'lib.rs'
    s=lib.read_text()
    assert s.count('\nmod xtc;\n')==1
    lib.write_text(s.replace('\nmod xtc;\n','\npub mod xtc;\n'))
    file=src/'publish_main.rs'
    file.write_text('use exact_toolchain::xtc;\n#[cfg(unix)]\nmod xtc_publish;\n'+
        replace(file.read_text(),'main','''    let mut reason=[0;64];
    let action=xtc::xtc_publish_main(false,false,&mut reason).unwrap();
    let text=std::str::from_utf8(&reason[..(action>>8) as usize]).unwrap();
    eprintln!("{}",exact_toolchain::Refusal::new("toolchain.unsupported-host",text));
    std::process::exit((action&255) as i32);'''))
    file=src/'catalog.rs'
    code=replace(file.read_text(),'install','        self.xtc_install_pages(origin)')
    file.write_text(code+'\n'+Path(__file__).with_name('pages_driver.rs').read_text())
    file=src/'publish.rs'
    s=file.read_text()
    i=s.index('    let current_hash = digest(current_record);')
    j=s.index('    })?;',i)
    s=s[:i]+'''    let current_hash = crate::xtc_publish::current_digest(current_record);
    let rows = catalog::derive_rows(&heads, |h| {
        crate::xtc_publish::record_of(&h.record_sha256, &current_hash, current_record, || signer.record(h))
'''+s[j:]
    j=s.index("impl<'a> Pending<'a> {")
    s=s[:j]+replace(s[j:],'new','        Self::xtc_new(origin,held,path,bytes)')
    s=s[:j]+replace(s[j:],'install','        self.xtc_install(directory,shown)')
    s+='\n'+Path(__file__).with_name('staged_driver.rs').read_text()
    s+='\n'+Path(__file__).with_name('held_driver.rs').read_text()
    driver=Path(__file__).with_name('durable_driver.rs').read_text()
    s=s.replace('struct Durable;', 'use exact_toolchain::release::sync_after_replace;\n'+driver)
    s=s.replace('    observe("write", "head", head.len());','    _row.consume();\n    observe("write", "head", head.len());')
    assert s.count('_row.consume();')==1
    j=s.index('    fn settle(&self,')
    s=s[:j]+replace(s[j:],'settle','        Durable::settle(file,&self.records,self.path.parent().expect("the ledger has a directory"))')
    i=s.index('fn load_signer(')
    s=replace(s,'load_signer','    xtc_load_signer(key_dir,key)')
    s=s[:i]+Path(__file__).with_name('signer_driver.rs').read_text()+'\n'+s[i:]
    s=replace(s,'record_path','    crate::xtc_publish::record_path(&self.records,hash)')
    s=s[:s.index('fn parse_positive_canonical_u64(')]+s[s.index('fn parse_freshness('):]
    assert s.count('let bridge_now = now.max(head.signed_at);')==1
    s=s.replace('let bridge_now = now.max(head.signed_at);','let bridge_now=xtc::xtc_publish_clock(now,head.signed_at).unwrap();')
    s=replace(s,'parse_freshness','    xtc_publish::freshness(raw)')
    s=replace(s,'main','''    let result=run();
    let action=xtc::xtc_publish_main(true,result.is_ok(),&mut []).unwrap();
    if action==0 { println!("{}",result.unwrap()); }
    else { eprintln!("{}",result.unwrap_err());std::process::exit(action as i32); }''')
    i=s.index('    match args {',s.index('fn run_args('))
    j=s.index('\n        _ => Err(refusal(',i)
    arms=s[i:j].split('    match args {')[1]
    # Keep the original effect bodies. K chooses the arm and withdrawal mode.
    patterns=[1,2,3,4,5,'6 | 7',8,9,'10 | 11','12 | 13']
    def choose(m):
        return '\n        ('+str(patterns.pop(0))+', '+m[1]+') =>'
    arms=re.sub(r'\n        (\[[^\]]+\])(?:\s+if [^=]*?(?:==|!=|<=).*?)?\s*=>',choose,arms,flags=re.S)
    assert not patterns and arms.count('pack != "--withdraw"')==2
    arms=arms.replace('pack != "--withdraw"','action==10 || action==12')
    file.write_text(s[:i]+'    let action=xtc_publish::action(args);\n    match (action,args) {'+arms+s[j:])
    file=src/'ledger.rs'
    s=file.read_text()
    s=replace(s,'recorded','        self.xtc_recorded(commit)')
    i=s.index('        self.bytes.extend_from_slice(head);')
    j=s.index('        observe("write"',i)
    s=s[:i]+'        self.xtc_extend(head);\n'+s[j:]
    s+='\n'+Path(__file__).with_name('headlog_driver.rs').read_text()
    i=s.index('        staged_file(parent, &self.bytes')
    j=s.index('\n    }',i)
    s=s[:i]+'        Durable::append(parent,&self.bytes,path,home)'+s[j:]
    i=s.index('        for line in bytes.split_inclusive')
    j=s.index('            heads.push(head);',i)
    s=s[:i]+'''        let mut rest=bytes.as_slice();
        while !rest.is_empty() {
            let n=crate::xtc::xtc_ledger_line(&rest[..rest.len().min(513)]).unwrap() as usize;
            if n==0 {return Err(invalid());}
            let head=verify_head(&rest[..n-1],key).map_err(|_| invalid())?;
            rest=&rest[n..];
            let prev=heads.last().map_or("",|h|h.target.as_str());
            if !crate::xtc::xtc_ledger_accept(heads.len() as u64,head.sequence,prev.as_bytes(),head.target.as_bytes()).unwrap() {
                return Err(invalid());
            }
'''+s[j:]
    i=s.index('\nfn next_sequence(sequence: u64)')
    file.write_text(s[:i]+replace(s[i:],'next_sequence','    crate::xtc_publish::next(sequence)'))
    file=src/'qualification.rs'
    s=replace(file.read_text(),'hex','    crate::xtc::xtc_qualify_hex(value.as_bytes(),len as u64).unwrap()')
    s=replace(s,'passed_legs','        LegInput::new(self).collect()')
    # Keep the entire test module, including the end of the file, byte-identical.
    start=s.index('impl Hourly {')
    driver=Path(__file__).with_name('legs_driver.rs').read_text()
    file.write_text(s[:start]+driver+'\n'+s[start:])
    file=src/'trust_ledger.rs'
    s=replace(file.read_text(),'load','        Self::xtc_load(home,name,trusted)')
    s=replace(s,'commit','        self.xtc_commit(path,home,key,trusted,next)')
    file.write_text(s+'\n'+Path(__file__).with_name('trustledger_driver.rs').read_text())
    file=src/'backup.rs'
    file.write_text(replace(file.read_text(),'domain_channel_sha256','    crate::xtc_publish::backup(domain,channel)'))
    shutil.copyfile(Path(__file__).with_name('origin_driver.rs'),src/'origin.rs')
    file=src/'backup.rs'
    s=file.read_text()
    i=s.index('        let behind =',s.index('    fn trust_covered('))
    j=s.index('        let raw_receipt =',i)
    k=s.index('        let receipt: [u8; TRUST_RECEIPT_BYTES]',j)
    end=s.index('\n    }',k)
    s=s[:i]+s[j:k]+'''        crate::xtc_publish::covered(&raw_receipt,signer.trust_ledger.floor(),signer.trust_ledger.raw_bytes())'''+s[end:]
    i=s.index('            let mut tr = [0u8; TRUST_RECEIPT_BYTES]')
    j=s.index('            Some(tr)',i)
    s=s[:i]+'            let tr=crate::xtc_publish::receipt(floor,trust_bytes);\n'+s[j:]
    i=s.index('        let ledger_covered = if')
    j=s.index('        let trust_covered =',i)
    s=s[:i]+'''        let (event, evidence) = if fs::symlink_metadata(&self.receipt)
            .is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound) {
            (0, Vec::new())
        } else {
            match read(&self.receipt,128,"backup-receipt","toolchain.backup-pending") {
                Ok(bytes) => (2,bytes),
                Err(_) => (1,Vec::new()),
            }
        };
        let ledger_covered = crate::xtc_publish::backed(event,ledger.bytes(),&evidence,ledger.heads.len(),
            |i| ledger.heads[i].signature.as_bytes(),|n| observe("hash","backed-ledger",n))?;
'''+s[j:]
    i=s.index('        let mut receipt = [0; RECEIPT_BYTES];')
    j=s.index('        let trust_receipt = if',i)
    s=s[:i]+'''        observe("hash","backup-ledger",ledger.len());
        let receipt=crate::xtc_publish::ledger_receipt(ledger);
'''+s[j:]
    i=s.index('            let expected_ack = format!')
    j=s.index('            if !confirmed',i)
    s=s[:i]+'''            let confirmed=crate::xtc_publish::ack(&stdout_buf,&trust_hash,truncated);
'''+s[j:]
    i=s.index('        let directory = self.receipt.parent()')
    j=s.index('\n    }',i)
    s=s[:i]+'        self.xtc_install_receipts(signer,receipt,trust_receipt,failed)'+s[j:]
    file.write_text(s+'\n'+Path(__file__).with_name('receipt_driver.rs').read_text())
