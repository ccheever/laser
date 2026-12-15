"""Leave the generic Data shapes, callback plumbing and store in Rust.
Replace the map's decision points and state in the disposable integration tree."""
import re

def adapt(s):
    s='use crate::pages_abi::*;\n'+s.replace('//!','//')
    def replace(start,end,body):
        nonlocal s
        a=s.index(start)
        b=s.index(end,a)
        s=s[:a]+body+s[b:]
    replace('    poisoned: bool,','    index: Index<K>', '    state: GcPagesControl,\n')
    s=re.sub(r'poisoned: false,\s*#\[cfg\(debug_assertions\)\]\s*fault: None,',
             'state: gc_pages_control(Self::SET).unwrap(),',s)
    s=s.replace('!self.poisoned || self.fault_is(0)','gc_pages_allowed(self.state).unwrap()')
    s=s.replace('self.fault = Some(fault);','self.state=gc_paged_map_inject(self.state,fault as u32).unwrap();')
    replace('        #[cfg(debug_assertions)]\n        {\n            self.fault.map',
            '    #[cfg(debug_assertions)]\n    pub fn inject',
            '        gc_pages_fault(self.state,_n as u32).unwrap()\n    }\n')
    for active in ['true','false']:
        s=s.replace(f'self.poisoned = {active};',f'self.state = gc_pages_window(self.state,{active}).unwrap();')
    replace('        if self.fault_is(5)', '        let mut equal', '''        match gc_pages_equivalence(self.state,self.len() as u32,other.len() as u32).unwrap() {
            0=>return false,
            2=>return self.rows==other.rows,
            _=>{}
        }
''')
    replace('        if let Some(at) = self.index.insert_if_absent', '    pub fn remove(&mut self', '''        let found=self.index.insert_if_absent(key,next);
        match gc_pages_row_action(self.state,false,found.is_some()).unwrap() {
            2=>panic!("seeded allocation failure"),
            5=>Some(self.unit.replace(value).unwrap()),
            6=>Some(std::mem::replace(&mut self.rows_mut().get_mut(found.unwrap()).unwrap().value,value)),
            7=>{self.unit=Some(value);None}
            8=>{
                let _shared=self.fault_is(3).then(||self.rows.clone());
                self.rows_mut().push(Entry{key,value});
                None
            }
            _=>unreachable!(),
        }
    }
    fn remove_slot(&mut self, stored: K, at: u32) -> V {
        let _shared=self.fault_is(3).then(||self.rows.clone());
        match gc_pages_row_action(self.state,true,true).unwrap() {
            1=>*self.at(&stored,at).1,
            2=>panic!("seeded allocation failure"),
            3=>{
                let v=*self.at(&stored,at).1;
                self.rows_mut().erase(at);
                v
            }
            4=>{
                let (removed,moved)=self.rows_mut().swap_remove_pair(at).unwrap();
                if let Some(tail)=moved {self.index.update_slot(&tail.key,at);}
                removed.value
            }
            _=>unreachable!(),
        }
    }
''')
    s=s.replace('if self.update(&key, update) {','if gc_pages_upsert_action(self.update(&key,update)).unwrap()==0 {')
    s=s.replace('if !pred(self.index.first_key()?) {','if gc_paged_map_pop_first_if(true,pred(self.index.first_key()?)).unwrap()!=2 {')
    s=s.replace('before - map.len()', 'gc_pages_pruned(before as u32,map.len() as u32).unwrap() as usize')
    s=s.replace('self.fault_is(4) || self.fault_is(6) || a.as_bytes() != b.as_bytes()',
                'gc_pages_changed(self.state,a.as_bytes(),b.as_bytes()).unwrap()')
    replace('            let walk_all =','            let entry =','''            let skip=gc_pages_skip(self.state,self.depth() as u32,before.depth() as u32).unwrap();
''')
    s=s.replace('!walk_all,','skip,')
    s=s.replace('let mut keys = Vec::new();','let mut keys = Index::new();')
    s=s.replace('keys.push(row.key);','keys.insert_if_absent(row.key,0);')
    replace('        keys.sort_unstable();','            compare(self.stored','''        for (&key,_) in keys.range(None,false) {
''')
    s=s.replace('if last.is_some_and(|last| last >= key) {','if !gc_pages_strict(last.is_some(),last.map_or(0, |k: K| (k.cmp(&key) as i32+2) as u32)).unwrap() {')
    return s
