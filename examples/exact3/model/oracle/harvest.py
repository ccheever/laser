"""Log inputs only in a disposable copy. Never use this binary for answers."""
import csv
import os
from pathlib import Path
import re
import shutil
import subprocess

s = Path(os.environ['S'])
probe = s / 'probe'
for name in ['model', 'explore']:
    shutil.copytree(s/'ref'/name, probe/name, dirs_exist_ok=True)
src = probe/'model/src'
def insert(file, anchor, code):
    p = src/file
    text = p.read_text()
    assert text.count(anchor)==1
    p.write_text(text.replace(anchor, anchor+code))
insert('protocol.rs','pub trait App: Clone {','\n    fn fixture_index(&self)->u16;')
insert('fixtures.rs','impl App for Fixture {','\n    fn fixture_index(&self)->u16{*self as u16}')
insert('engine.rs','impl<A: App> Model<A> {',r'''
    #[cfg(test)]
    fn harvest(&self, input:&Command) {
        let thread=std::thread::current();
        let name=thread.name().unwrap();
        if name.contains("mutants_are_found") || name.contains("exhaustive_gate") || self.fault.is_some() {return}
        let mut commands=self.records.iter().map(|r|r.input.to_text()).collect::<Vec<_>>();
        commands.push(input.to_text());
        eprintln!("VECTOR\t{name}\t{}\t{}\t{}\t{}",self.app.fixture_index(),self.press as u8, self.session,commands.join("\t"));
    }
''')
insert('engine.rs','fn step(&mut self, command: Command) -> Response {','\n        #[cfg(test)] self.harvest(&command);')
insert('engine.rs','let mut record = Record::new(self.records.len() as u64, input);','\n        #[cfg(test)] self.harvest(&record.input);')
env=dict(os.environ,CARGO_TARGET_DIR=str(s/'probe-target'))
with open(s/'probe.log','w') as log:
    subprocess.run(['cargo','test','--release','--offline','--locked','--','--nocapture','--test-threads=1'],cwd=probe/'model',stderr=log,stdout=log,env=env,check=True)
rows=set()
for line in (s/'probe.log').read_text().splitlines():
    if 'VECTOR\t' in line:
        name,app,mode,session,*steps=line.split('VECTOR\t',1)[1].split('\t')
        # The initial namespace is 200 only in sessions_are_isolated.
        namespace=200 if name.endswith('sessions_are_isolated') and session=='200' else 100
        rows.add((name,int(app),int(mode),namespace,tuple(steps)))
for fault,app,commands in re.findall(r'MUTANT (\w+) \w+\nexact-schedule 2 (\d+) 0\n(.*?)\n\n',(s/'tests.log').read_text(),re.S):
    rows.add(('mutant_'+fault,int(app),0,100,tuple(commands.splitlines())))
assert sum(name.startswith('mutant_') for name,*_ in rows)==48
# Retain maximal prefixes. Each response in a prefix is included in mode 7.
sorted_rows=sorted(rows)
with open(s/'inputs.tsv','w') as f:
    for i,row in enumerate(sorted_rows):
        if i+1<len(sorted_rows):
            nxt=sorted_rows[i+1]
            if row[:4]==nxt[:4] and row[4]==nxt[4][:len(row[4])]: continue
        print(*row[:4],*row[4],sep='\t',file=f)
print('harvested',len(sorted_rows),'prefixes')

# Boundary schedules from the independent audit. The reference alone
# evaluates the inputs, including the hand-encoded restore images.
def restore(state='', orders=(), ticket=1, operation=None):
    requests='exact-requests 2\n'
    held=[]
    for j,order in enumerate(orders,1):
        held.append(f'{j} 0 1 0 recover 0 {order} 1 0 1')
        requests+=f'{j} 0 1 0 1 0  0 pending\n'
    image=f'exact-durable 2 100 {ticket} {operation or 1+len(held)}\n{state}\n\n{requests.encode().hex()}\n'+ '\n'.join(held).encode().hex()
    return 'restore-from '+image.encode().hex()
create=['create 0 Visit 1','create 1 Component 2','create 2 Argument 3']
with open(s/'inputs.tsv','a') as f:
    def audit(id,app,commands,session=100):
        print('audit_'+id,app,0,session,*commands,sep='\t',file=f)
    audit('B',4,[restore('1 -922337203685477581')]+create+['call post 3 0','drain','deliver 1 0 value 0'])
    audit('B_limit',4,[restore('1 -922337203685477580')]+create+['call post 3 0','drain','deliver 1 0 value 0'])
    audit('E',6,create+[restore(),'create 0 Visit 7'])
    audit('F',2,create+['call post 3 0','drain','call post 3 0','call post 3 1','call Boot 3 2'])
    audit('K',6,[restore(orders=['send 5','read 7'])])
    audit('K_held',6,[restore(orders=['send 5','send 5','read 7','read 5','read 65535'])])
    audit('ticket',6,[restore(orders=['independent 0'],ticket=2**64-1)])
    audit('session_one',6,['end','restore'],2**64-1)
    audit('session_two',6,['end','restore']*2,2**64-2)
    for app in (3,6):
        for ticket,op in [(1,2**64-1),(2**64-1,1)]:
            audit(f'durable_wrap_{app}_{ticket}',app,[restore(ticket=ticket,operation=op)]+create+['call post 3 0','drain','drain','drain'])
    audit('law_query',6,[restore('42 7')])
