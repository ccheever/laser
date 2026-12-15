use crate::k;
for f in self.files.values_mut() {
    f.referenced=k::sw_publish_clear(f.values,f.referenced).unwrap();
}
let mut state=[0;3];
assert!(k::sw_job_reset(&mut state,true).unwrap());
let mut pins:Vec<[u64;4]>=Vec::new();
let mut reached=Vec::<[u64;2]>::new();
#[cfg(any(test,feature="observe"))]
let parts_only=self.seed==super::Seed::PartsOnly;
#[cfg(not(any(test,feature="observe")))]
let parts_only=false;
let emptying=self.emptying().map_or(0,|f|u64::from(f)+1);
#[cfg(any(test,feature="observe"))]
let mut left=false;
for at in 0..self.list.len() {
    let parts=self.load(files,at)?;
    reached.extend(parts.iter().map(|p|[p.file.into(),p.length.into()]));
    let io=PageIo{parts:self,files,out:None};
    for r in Table::new(io).pages(self.list[at].root)? {
        if !k::sw_publish_page(parts_only,emptying,r.file).unwrap() {
            #[cfg(any(test,feature="observe"))]
            {left=true;}
            continue;
        }
        reached.push([r.file.into(),PAGE as u64]);
        let size=k::sw_job_storage(state[1],pins.len().try_into().unwrap()).unwrap();
        assert_ne!(size,u32::MAX);
        if size as usize!=pins.len() {
            pins.resize(size as usize,[0;4]);
            assert!(k::sw_job_grow(&state,pins.as_flattened_mut()).unwrap());
        }
        assert_ne!(k::sw_job_pin(&mut state,pins.as_flattened_mut(),r.file,r.offset).unwrap(),u32::MAX);
    }
}
#[cfg(any(test,feature="observe"))]
{self.left=left;}
self.pages.borrow_mut().retain(|&(file,offset),_|k::sw_job_lookup(&state,pins.as_flattened(),file,offset).unwrap()!=u32::MAX);
let mut totals=self.files.values().map(|f|[f.number as u64,f.values as u64,f.referenced]).collect::<Vec<_>>();
let ok=k::sw_publish_reached(totals.as_flattened_mut(),reached.as_flattened()).unwrap();
for (f,w) in self.files.values_mut().zip(totals) {
    f.referenced=w[2];
}
if ok { Ok(()) } else { Err(crate::format::damage("a table names a run file of parts the layout does not list")) }
