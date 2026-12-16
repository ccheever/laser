"""Expose scalar work state and transfer the captured collector's pages."""
from pathlib import Path

def stage(engine):
    work=engine/'work.rs'
    s=work.read_text().replace('\n    steps: u8,','\n    pub(crate) steps: u8,')
    work.write_text(s+'''
impl<T> Parts<T> {
    pub(crate) fn into_prepare_pages(self)->(Vec<Vec<T>>,Vec<T>){ (self.full,self.last) }
}
''')
    items=engine/'items.rs'
    items.write_text(items.read_text()+'''
impl Items {
    pub(crate) fn take_prepare_pages(&mut self)->(exact_layout::FragmentArena,Vec<Vec<Item>>,Vec<Item>){
        let (full,tail)=core::mem::take(&mut self.items).into_prepare_pages();
        (self.releases.take().unwrap(),full,tail)
    }
}
''')
    path=engine/'lines/prepare.rs'
    s=path.read_text()
    s=s.replace('let task = Box::pin(async move {','let input=TeInput(items);\n        let task = Box::pin(async move {')
    s=s.replace('Prepared::prepare_steps(&items, styles, settings','Prepared::prepare_steps(&input.0, styles, settings')
    s=s.replace('drop(items);','drop(input);')
    i=s.index('let work = &mut work;',s.index('async fn prepare_steps'))
    body=s[i:].replace('''if work.due_chunk(chunk.len()) {
                    crate::work::checkpoint().await;
                }''','charge_prepare!(chunk.len());').replace('charge!(work);','charge_prepare!(1);')
    charges='''
        let mut schedule_store=prep_schedule::host::Session::new(1).unwrap();
        schedule_store.create(0).unwrap();
        macro_rules! charge_prepare {
            ($n:expr) => {{
                let value=schedule_store.charge(0,work.steps as u32,$n as u32,work.can_wait_for_shaping).unwrap();
                assert!(value<512);
                work.steps=value as u8;
                if value>=256 {
                    crate::work::checkpoint().await;
                    assert!(schedule_store.resume(0).unwrap());
                }
            }};
        }'''
    before=s[:i].replace('let mut work = crate::work::Work::scheduled(releases);',
                         'let mut work = crate::work::Work::scheduled(releases);'+charges)
    before=before.replace('charge!(work);','charge_prepare!(1);')
    s=before+body.replace('let work = &mut work;', 'let work = &mut work;'+charges,1)
    assert 'charge!(work);' not in s
    path.write_text(s+(Path(__file__).parent/'retire.rs').read_text())
