from work import *
def install(src):
    effects(src)
    f=src.parent/'incremental.rs'
    with f.open('a') as dst:dst.write('\nmod obs_wire;\n')
    (src/'obs_wire.rs').write_text(Path('oracle/adapter/row.rs').read_text()+Path('oracle/adapter/summary.rs').read_text()+Path('oracle/log.rs').read_text()+Path('oracle/scenarios.rs').read_text()+Path('oracle/compare_cases.rs').read_text()+Path('oracle/reference_debug.rs').read_text())
    f=src/'observe.rs'
    s=replace_fn(f.read_text().replace('self.save_observed_for_txn(node);','self.save_observed_for_txn(node); crate::fragment::begin_actions();'),'record_observation_inner',lambda b:Path('oracle/record.rs').read_text().replace('BODY',b))
    s=replace_fn(s,'parent_summary_eq',lambda b:Path('oracle/summary.rs').read_text().replace('BODY',b))
    f.write_text(s)
    with (src/'children.rs').open('a') as dst:dst.write('\n'+'fn observed_step(j:&LayoutJob,node:NodeKey,obs:&ObservedNode)->u64 {if j.asked_above(node,obs,false).is_ok() {2} else {0}}\nfn observed_next(s:&Saved)->u64 {s.next as u64}\n'+Path('oracle/children_cases.rs').read_text())
    with (src/'state.rs').open('a') as dst:
        dst.write('\nuse super::obs_wire;\n'+Path('oracle/adapter/state.rs').read_text().split('mod compare;')[1]+Path('oracle/state_cases.rs').read_text())
    log=OUT/'observed.txt'
    log.write_text('')
    return log
def effects(src):
    f=src.parent/'fragment.rs'
    s=f.read_text()
    for i,name in enumerate(('retain_space','retain','release_space','release'),1):
        pat=r'(fn '+name+r'\(&self, id: \w+\) \{)'
        s,n=re.subn(pat,lambda m:m[0]+f'\n        observe_action({i},id.0);',s)
        assert n==1,(name,n)
    f.write_text(s+Path('oracle/effects.rs').read_text())

if __name__=='__main__':
    w=workspace('trace')
    file=install(w/'layout/api/src/incremental')
    suite(w,'exact-layout',{'OBS_ROWS':str(file)},('--lib','--tests'))
