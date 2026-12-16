"""Negative control. Build these faults only in a separate example."""
from pathlib import Path

def seed(crate):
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
    (src/'lib.rs').write_text(lib)
    (src/'worker.rs').write_text(worker)
    io=Path('oracle/adapter/io.rs').read_text()
    io=inject(io,'-> Result<String, String> {','revision','Ok("0000000000000000".into())')
    io=inject(io,'-> String {','text','"seed".into()')
    io=inject(io,'-> Refused {','refuse','Refused::new(Code::Unknown,"seed","seed")')
    (src/'io.rs').write_text(io)
    (src.parent/'skips.rs').write_text(client)
    return entries
