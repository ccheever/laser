from pathlib import Path
import re,os
p=Path('data/actor-api/src/lib.rs')
original=p.read_text()
defs=original.split('impl StrictState {')[0].replace('#![forbid(unsafe_code)]','').replace('{BTreeMap, HashMap, VecDeque}','BTreeMap')
defs=defs[:defs.index('impl From<BudgetError>')]+defs[defs.index('pub use exact_model::InstanceKey;'):]
defs+=original[original.index('/// Generated correlation'):original.index('struct StreamState')]
defs+=original[original.index('pub struct ActorDoor'):original.index('    streams: HashMap')]
defs+='    region: std::sync::Mutex<Vec<u64>>,\n}\n'
src=original[original.index('impl StrictState'):original.index('/// Generated correlation')]
methods=re.findall(r'pub fn (\w+)\((.*?)\) -> ([^{]+)\{',src)
assert len(methods)==13
defs+='impl StrictState {\n'
event=0
for name,args,ty in methods:
    defs+=f'pub fn {name}({args})->{ty}{{\n'
    if name=='can_send_request_bytes':
        defs+='k::actor_strict(&mut words(self),12,0).unwrap()==1}\n'
        continue
    arg='0'
    if name=='begin':arg='op_id.0'
    elif ',' in args:arg=args.split(',')[1].split(':')[0]
    state='[0;4]' if not event else 'words(&self)'
    defs+=f'let mut s={state};let status=k::actor_strict(&mut s,{event},{arg}).unwrap();'
    if event:
        defs+=f'if status!=0{{return Err(ActorError::InvalidTransition(transition(status)))}} Ok(unpack(s))}}\n'
    else: defs+='assert_eq!(status,0);unpack(s)}\n'
    event+=1
defs+='}\nuse StrictState::*;\n'
here=Path(__file__).resolve().parent
defs+=(here.parent/'main.rs').read_text().split('fn words',1)[1].split('fn main()',1)[0].join(['fn words',''])
defs+='''
fn unpack([stage,id,attempt_id,prepared]:[u64;4])->StrictState {
 let op_id=DurableOpId(id);
 match stage {
 0=>AcceptedIntent{op_id,preconnect_prepared:prepared!=0},
 1=>StrictCommitted{op_id,attempt_id},2=>ExternalAuthorized{op_id,attempt_id},
 3=>RevertedDefiniteRefusal{op_id},4=>UnknownStoreCommit{op_id},
 5=>UnknownExternalAttempt{op_id,attempt_id},6=>Settled{op_id},_=>unreachable!()
 }
}
'''
p.write_text(defs+(here/'api.rs').read_text())
