"""Install the shared K selection and the data-owned clock journal suffix."""
from pathlib import Path
import re

def dispatch(code):
    # The trait order is the published operation number, including cfg arms.
    trait=code.split('pub trait DataPath {',1)[1].split('\n}',1)[0]
    methods=re.findall(r'    fn (\w+)\(',trait)
    assert len(methods)==12
    start=code.index('impl<const EDITS: bool')
    for enabled in ['false','true']:
        stop=code.index('\n}',start)
        impl=code[start:stop]
        assert 'for CoreEngine<'+enabled+',' in impl
        for op,name in enumerate(methods):
            a=impl.index('{',impl.index('    fn '+name+'('))+1
            b=impl.index('\n    }',a)
            invoke=impl[a:b].strip()
            same='cap.info().session==self.view.scene.session()' if op==2 else 'true'
            request=f'ce_bindings::ce_data_dispatch({enabled},SELECT,{op},{same}).unwrap()'
            if enabled=='false' and 4<=op<=7:
                invoke=invoke.split(' {\n',1)[1].split('\n        }',1)[0].strip()
            verdict='Verdict::ALL[(action&255) as usize]'
            if op==2: result='Err('+verdict+')'
            elif op<4: result=verdict
            elif op==6: result='('+verdict+',false)'
            elif op==7: result='()'
            else: result='Default::default()'
            guard='256..=511' if op<4 or op==6 else ('5' if op<8 else '6')
            call='        let action='+request+';\n        match action {\n'
            if enabled=='true' or 4<=op<=7:
                call+='            1=>{'+invoke+'},\n'
            call+='            '+guard+'=>'+result+',\n            _=>panic!("invalid K DataPath command"),\n        }'
            impl=impl[:a]+'\n'+call+impl[b:]
        code=code[:start]+impl+code[stop:]
        start=code.index('impl<const EDITS: bool',start+len(impl))
    return code

def turns(code):
    # Use the same typed payload conversion as the state owner. Only these
    # two clock calls need direct recording while the session is borrowed.
    driver=Path(__file__).resolve().parents[3]/'state/oracle/adapter/journal.rs'
    source=driver.read_text()
    record=source[source.index('pub(super) fn record_with_arrival('):]
    record=record.replace('pub(super) fn record_with_arrival(', 'fn ce_data_record(').replace('state_k::','ce_bindings::')
    start='''let mut clock_log=ce_bindings::ce_data_turn_begin(self.log.forgotten,self.log.turns.len().try_into().unwrap()).unwrap();
        let mut handles=Vec::new();'''
    index='let index = self.log.forgotten + self.log.turns.len() as u64;'
    assert code.count(index)==2
    code=code.replace('let mut frame=[0u64;13];',start+'\n        let mut frame=[0u64;13];')
    code=code.replace(index,'let index=ce_bindings::ce_data_turn_index(&clock_log).unwrap();',1)
    code=code.replace(index,start+'\n        let index=ce_bindings::ce_data_turn_index(&clock_log).unwrap();')
    code=code.replace('let turn_pos = self.log.turns.len();','')
    code=code.replace('journal::record_with_arrival(', 'ce_data_record(')
    assert code.count('ce_data_record(')==2
    for indent in ['                ','        ']:
        begin=code.index('\n'+indent+'ce_data_record(')
        end=code.index('\n'+indent+');',begin)+len(indent)+3
        commit='''
        handles.push(0);
        let id=ce_bindings::ce_data_turn_append(&mut clock_log,&mut handles,index,self.log.turns.len().try_into().unwrap()).unwrap();
        assert_ne!(id,0,"clock journal append refused");'''
        code=code[:end]+commit+code[end:]
    code=code.replace('dev_turns.push((turn_pos, index,','dev_turns.push(((id-1) as usize, index,')
    return code+'\n'+record
