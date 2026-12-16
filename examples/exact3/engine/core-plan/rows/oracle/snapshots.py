"""Replay the private Rust API through both real wrappers and perturb each entry."""
import json,os,shutil,subprocess,witness
from pathlib import Path

def exercise(work):
    folder=work/'snapshots'
    state=folder/'state'
    state.mkdir(parents=True,exist_ok=True)
    shutil.copy(work/'walk.rs',folder)
    (folder/'store.rs').write_text(witness.binding((work/'abi/store.rs').read_text(),witness.maps.values()))
    cases=[]
    def intercept(src,fn,tag,early):
        key=tag+'.'+fn
        cases.append(key)
        start=src.index('{',src.index('fn '+fn+'('))+1
        return src[:start]+'\nif std::env::var("CP_ROWS_SKIP").as_deref()==Ok("'+key+'"){'+early+'}\n'+src[start:]
    index=Path('oracle/adapter/index.rs').read_text()
    for fn,early in [('clone','return Self::default()'),('drop','return'),('write','return'),
                     ('count','return 0'),('len','return 0'),('get','return None'),
                     ('indexed','return 0'),('insert','return'),('remove','return')]:
        index=intercept(index,fn,'index',early+';')
    (state/'index.rs').write_text(witness.watch(index,{k:v for k,v in witness.maps.items() if k.startswith('index.')}))
    readers=Path('oracle/adapter/readers.rs').read_text()
    for fn,early in [('member','return false'),('count','return 0'),('contains','return false'),('add','return'),('change','return')]:
        readers=intercept(readers,fn,'readers',early+';')
    # The opaque iterator result needs the same concrete type on both paths.
    for fn,old,new in [('ids','0..self.count(cell)','0..if bypass {0}else{self.count(cell)}'),
                       ('cells','let mut cell=[0];','if bypass {return None;} let mut cell=[0];')]:
        key='readers.'+fn
        cases.append(key)
        start=readers.index('{',readers.index('fn '+fn+'('))+1
        readers=readers[:start]+'\nlet bypass=std::env::var("CP_ROWS_SKIP").as_deref()==Ok("'+key+'");\n'+readers[start:]
        assert old in readers
        readers=readers.replace(old,new)
    (state/'readers.rs').write_text(witness.watch(readers,{k:v for k,v in witness.maps.items() if k.startswith('readers.')}))
    driver=Path('oracle/maps.rs').read_text().replace('extern crate exact_core_plan;','')
    driver=driver.replace('mod state {','mod state { #[allow(dead_code,unused_imports)] mod storage{include!("store.rs");}')
    driver=driver.replace('|v|*v as u64','|v|v as u64').replace('positions[id],positions[&id.to_string()]','positions.indexed(id) as u64+1,pos')
    driver=driver.replace('let mut saved=None;', '''let mut saved=None;
        let s=index::Snapshot::default();
        let token=s.token;
        let observer=s.owner.clone();
        drop(s);
        assert_eq!(observer.borrow_mut().fork(0,token).unwrap(),0);
        let mut extra=Readers::default();
        extra.add(0,"x");
        assert!(extra.member("x"));
        extra.add(usize::MAX,"max");
        assert_eq!(extra.cells().collect::<Vec<_>>(),[0,usize::MAX]);
        positions.insert("max",usize::MAX);
        assert_eq!(positions.get("max"),Some(usize::MAX));
        positions.remove("max");
        let long="λ".repeat(100);
        extra.add(5,&long);
        let snapshot=extra.clone();
        extra.change(5,&long,false);
        assert_eq!(snapshot.ids(5).collect::<Vec<_>>(),[long]);
        assert!(!extra.contains(5));''')
    (folder/'driver.rs').write_text(driver+'\n'+witness.module())
    cmd='rustc --edition=2021 driver.rs -L ../abi -lstatic=rowstore'.split()
    subprocess.run(cmd,cwd=folder,check=True)
    expected=Path('oracle/maps.tsv').read_bytes()
    assert subprocess.check_output(['./driver'],cwd=folder)==expected
    for case in cases:
        r=subprocess.run(['./driver'],env=dict(os.environ,CP_ROWS_SKIP=case),cwd=folder,capture_output=True,timeout=10)
        assert r.returncode in (0,101) and (r.returncode or r.stdout!=expected),case
    observed=witness.controls(folder,['./driver'],witness.maps)
    result=dict(call_checks=observed,command=' '.join(cmd)+' && ./driver',exit=0,vectors=len(expected.splitlines()),refused=len(cases),skipped=cases)
    print(result,flush=True)
    return result

if __name__=='__main__':
    from check import identity,work
    result=exercise(work)
    (work/'adapter-evidence.json').write_text(json.dumps({**identity,**result},indent=2)+'\n')
