"""Read the actual mark stream and the injected AllByMask outcome."""
from pathlib import Path
import sys,shutil
src,dst=map(Path,sys.argv[1:])
shutil.copytree(src,dst,dirs_exist_ok=True)
with (dst/'spatial/meter.rs').open('a') as f:
    f.write('''
pub fn marks(w:&World)->exact_game_core::engine::Marks<'_>{
    exact_game_core::engine::marks(w,&w.capability::<Meter>().0)
}
''')
p=dst/'spatial/layers.rs'
s=p.read_text()
def insert(marker,body):
    global s
    assert s.count(marker)==1
    s=s.replace(marker,marker+'\n'+body)
insert('let v = spatial::of(w);','''
        let mut data=Vec::new();
        for &e in &all{
            let mask=v.reader().get::<Layers>(e).map_or(u32::MAX,|l|l.0);
            data.extend(mask.to_le_bytes());
        }
        let hits=v.within(Vec3::new(0.,0.5,0.5),10.,Filter::ALL);
        for e in &all{data.push(hits.contains(e) as u8);}
        std::fs::write(if seeds.is_empty(){"all"}else{"masked"},data).unwrap();''')
insert('let all = spatial::of(w).within(Vec3::ZERO, 10.0, Filter::ALL);','let since=meter::marks(w).revision();')
insert('assert_eq!(meter::work(w).rows, 2);','''
        let marks=meter::marks(w);
        let mut trace=vec![];
        trace.extend(meter::work(w).rows.to_le_bytes());
        for i in marks.marked::<WorldPose>(since).chain(marks.marked::<Extent>(since)).chain(marks.marked::<Layers>(since)){
            trace.extend(i.to_le_bytes());
        }
        std::fs::write("marks",trace).unwrap();''')
p.write_text(s)
base=dst/'spatial'
shutil.copy(Path(__file__).with_name('law_trace.rs'),base/'law_trace.rs')
with (base/'main.rs').open('a') as f:
    f.write('mod law_trace;\n#[cfg(law_abi)] mod law_k { include!(env!("LAW_BINDINGS")); }\n')
p=base/'batch.rs'
s=p.read_text().replace('fn compare<T: std::fmt::Debug>','fn compare<T: std::fmt::Debug + law_trace::Encode>')
insert('let order = alone.iter().zip(&batch).position(|(a, b)| !same(a, b));','law_trace::compare(&alone,&batch,order,Some((alone_cells,batch_cells)));')
p.write_text(s)
p=base/'edges.rs'
s=p.read_text()
insert('assert_eq!(meter::work(w).fallback_cells > 0, sparse);','law_trace::fallback(sparse,meter::work(w).fallback_cells);')
insert('let expected = brute_nearest(&all, point, None, q.k, &Made::ALL);','law_trace::compare(&[expected.clone()],&[found.clone()],(!same_near(&found,&expected)).then_some(0),None);')
for op,call,expected in [('one','v.nearest(p, q.max, q.k, q.filter)','expected'),('set','v.candidates(&q)','candidates')]:
    s=s.replace(f'{call} == {expected},',f'{{let {op}={call};law_trace::compare(&[{expected}.clone()],&[{op}.clone()],({op}!={expected}).then_some(0),None);{op}=={expected}}},')
for call,expected in [('v.nearest_each(&[q, q], &mut out);','expected'),('v.candidates_each(&[q, q], &mut out);','candidates')]:
    insert(call,f'law_trace::compare(&[{expected}.clone(),{expected}.clone()],&out,out.iter().position(|v|*v!={expected}),None);')
p.write_text(s)
