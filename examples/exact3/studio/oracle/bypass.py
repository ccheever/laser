"""Negative control. Build these faults only in a separate example."""
from pathlib import Path

import challenge, re

def seed(crate,abi):
    client=Path('oracle/cases.rs').read_text()
    start=client.index('use exact_studio::{')
    end=client.index(';',start)
    client=client[:start]+'#[path="seed/lib.rs"] mod mutant;\nuse mutant::{api::{self,*},Board,Hosts}'+client[end:]
    src=crate/'examples/seed'
    src.mkdir(exist_ok=True,parents=True)
    lib=Path('oracle/adapter/lib.rs').read_text()
    worker=Path('oracle/adapter/worker.rs').read_text()
    entries=[]
    def inject(body,marker,label,result):
        assert body.count(marker)==1,marker
        entries.append(label)
        return body.replace(marker,marker+f'\nif std::env::var("STUDIO_SKIP").as_deref()==Ok("{label}") {{ return {result}; }}')
    error='Err(Refused::new(Code::Unknown,"seed","seed"))'
    lib=inject(lib,') -> Result<Self, Refused> {','new',error)
    lib=inject(lib,'fn call(&mut self, op: Op) -> Result<Said, Refused> {','call',error)
    lib=inject(lib,'fn drop(&mut self) {','drop','()')
    worker=inject(worker,'let sc = self.scenario;', 'worker',f'({error},None)')
    loans=Path('oracle/adapter/loans.rs').read_text()
    loans=inject(loans,'fn verdict(tag: Verdict) -> String {','verdict','"stub".into()')
    loans=inject(loans,'fn compare(a: &[u8], b: &[u8]) -> (&\'static [u8], &\'static [u8]) {','compare','(b"",b"x")')
    loans=inject(loans,'fn digest(design: &[u8], source: &[u8], chunk: usize) -> String {','digest','"0000000000000000".into()')
    loans=inject(loans,'fn message(reason: u32, fix: bool, fields: [&str; 3], number: u64) -> String {','message','"stub".into()')
    (src/'loans.rs').write_text(loans)
    client=client.replace('fn main() {','fn main() { if std::env::args().nth(1).as_deref()==Some("carrier") { return mutant::carrier_cases(); }')
    # Force the large-field transport on ordinary scripts in this copy.
    worker=worker.replace('if fields.iter().any', 'if (large() && s[SW_PC]==13) || fields.iter().any')
    (src/'worker.rs').write_text(worker)
    lib=lib.replace('if !fits(a.len())','if large() || !fits(a.len())')
    lib+='\nfn large()->bool { std::env::var_os("STUDIO_WINDOWS").is_some() }\n'

    io=Path('oracle/adapter/io.rs').read_text()
    io=inject(io,'-> Result<String, String> {','revision','Ok("0000000000000000".into())')
    io=inject(io,'-> String {','text','"seed".into()')
    io=inject(io,'-> Refused {','refuse','Refused::new(Code::Unknown,"seed","seed")')
    io=io.replace('if capacity == 0 {','if large() || capacity == 0 {',1)
    io=io.replace('if !fits(design.len())','if large() || !fits(design.len())')
    (src/'io.rs').write_text(io)
    lib=challenge.instrument(lib,entries,challenge.BOARD,abi)
    (src/'lib.rs').write_text(lib+'\n'+Path('oracle/carrier.rs').read_text())
    # The stock module is confined to this negative-control executable.
    stock=Path('oracle/cases.rs').read_text().replace('use exact_studio::{','use super::original::{')
    stock=stock.replace('fn main() {','pub fn main() {')
    client=client.replace('fn main() {','fn challenged() {')
    client=re.sub(r'(?m)^( +)(println!.*;)$',r'\1if !masked() { \2 }',client)
    assert client.count('if !masked()')==2
    wrapper='''
#[path="../src/reference.rs"] mod original;
fn masked() -> bool { std::env::var_os("STUDIO_MASK").is_some() }
fn main() {
    challenged();
    if masked() { stock::main(); }
}
mod stock {
'''
    (src.parent/'skips.rs').write_text(client+wrapper+stock+'\n}\n')
    return entries
