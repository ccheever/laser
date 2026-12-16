"""Supplementary Rust-only cache diagnostic for the mechanism matrix."""
from theme_probe import build,root,tree,offline
import json,os,re,subprocess

observe='''
        if slot<16 && !plan.theme.is_empty() {
            use std::cell::Cell;
            use std::hash::{Hash,Hasher};
            thread_local! {
                static LAST: Cell<[Option<(PlanAt,u64)>;16]> = const { Cell::new([None;16]) };
            }
            let mut hash=std::collections::hash_map::DefaultHasher::new();
            for row in plan.theme.iter() {
                plan.str(row.name).hash(&mut hash);
                plan.str(row.role).hash(&mut hash);
                row.kind.hash(&mut hash);
                let value=match row.slices.len {
                    0=>row.value,
                    len=>plan.theme_slices[(row.slices.start+tuple.min(len-1)) as usize].value
                };
                plan.str(value).hash(&mut hash);
            }
            let input=(at,hash.finish());
            LAST.with(|last|{
                let mut before=last.get();
                if tables.get(slot).is_some_and(Option::is_some) &&
                    before[slot].is_some_and(|(key,value)| key==at && value!=input.1) {
                    eprintln!("changed theme for slot {slot}, first name {:?}",plan.str(plan.theme[0].name));
                    if std::env::var_os("PROBE_REFRESH").is_some() { tables[slot]=None; }
                }
                if tables.get(slot).is_none_or(Option::is_none) {
                    before[slot]=Some(input);
                    last.set(before);
                }
            });
        }
'''

def trials():
    binary,cmd=build('mechanism_matrix',observe)
    case='every_mechanism_and_pair_publishes'
    data=dict(command=' '.join(cmd),test=case,rust=os.environ['EXACT3_PIN'],
              rustc=subprocess.check_output(['rustc','--version'],text=True).strip())
    for arm in ('observe','refresh'):
        env=dict(os.environ)
        env.pop('PROBE_REFRESH',None)
        if arm=='refresh':env['PROBE_REFRESH']='1'
        data[arm]=[]
        for i in range(3):
            p=subprocess.run(offline([binary,'--exact',case,'--nocapture']),cwd=tree/'web',
                env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
            (root/f'matrix-{arm}-{i}.log').write_text(p.stdout)
            assert p.returncode in (0,101)
            counts=re.search(r'MATRIX mechanisms=(\d+) pairs=(\d+) accepted=(\d+)/(\d+) documents=(\d+)',p.stdout)
            assert counts,p.stdout[-300:]
            sample=dict(exit=p.returncode,counts=list(map(int,counts.groups())),
                changed=re.findall(r'changed theme for slot .*',p.stdout),
                failures=re.findall(r'([\w+-]+): \[Diagnostic',p.stdout))
            data[arm].append(sample)
            print(arm,i,sample,flush=True)
            (root/'matrix.json').write_text(json.dumps(data,indent=2)+'\n')

if __name__=='__main__':trials()
