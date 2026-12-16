use crate::fw;

#[derive(Default)]
struct Ids(Vec<String>);
impl Ids {
    fn id(&mut self, text:&str)->u32 {
        if let Some(i)=self.0.iter().position(|s|s==text) {return i.try_into().unwrap()}
        let i=self.0.len();
        self.0.push(text.into());
        i.try_into().unwrap()
    }
}

fn stale_files<'a>(snap:&'a Snapshot, seen:&BTreeMap<String,String>)->Vec<&'a String> {
    let mut ids=Ids::default();
    let files:Vec<_>=snap.iter().flat_map(|(p,_,d)|[ids.id(p),ids.id(d)]).collect();
    let claims:Vec<_>=seen.iter().flat_map(|(p,d)|[ids.id(p),ids.id(d)]).collect();
    let mut dst=vec![0;snap.len()];
    let n=fw::cli_fw_conflicts(&files,&claims,&mut dst).unwrap();
    dst[..usize::try_from(n).unwrap()].iter().map(|&i|&snap[i as usize].0).collect()
}
fn touched_names(design:&str, planned:&exact_forma::Planned,
                 before:Option<Option<Vec<String>>>,after:Option<Option<Vec<String>>>,slots:bool)->(Vec<String>,bool) {
    let mut ids=Ids::default();
    let app=ids.id(design);
    let changed:Vec<_>=planned.changed.iter().flat_map(|(f,t)|[ids.id(f),ids.id(t)]).collect();
    let mut encode=|side:Option<Option<Vec<String>>>|->(u32,Vec<u32>){
        match side {
            None=>(0,vec![]),Some(None)=>(2,vec![]),
            Some(Some(names))=>(1,names.iter().map(|x|ids.id(x)).collect())
        }
    };
    let (a,old)=encode(before);
    let (b,new)=encode(after);
    let mut dst=vec![0;planned.changed.len()+old.len()];
    let n=fw::cli_fw_touched(app,&changed,&old,&new,a,b,slots,&mut dst).unwrap();
    if n== -4 {return (vec![],true)}
    (dst[..usize::try_from(n).unwrap()].iter().map(|&id|ids.0[id as usize].clone()).collect(),false)
}
