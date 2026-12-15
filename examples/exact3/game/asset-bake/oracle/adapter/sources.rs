// Owns only backing loans and borrowed projections. K fills all slots,
// selects the two duplicate policies and answers key lookups.
struct FileIndex<'a>{
    paths:Vec<&'a str>, names:Vec<u8>, rows:Vec<u32>, raw:Vec<u32>,
    assets:Vec<u32>, imports:Vec<u32>,
}
fn path_bytes<'a>(items:impl Iterator<Item=&'a str>)->(Vec<u8>,Vec<u32>){
    let (mut data,mut rows)=(vec![],vec![]);
    for name in items{
        rows.push(data.len()as u32);
        data.extend(name.as_bytes());
        rows.push(data.len()as u32);
    }
    (data,rows)
}
impl<'a> FileIndex<'a>{
    fn new(files:&'a [(String,Vec<u8>)])->Self{
        let n=files.len();
        let (names,rows)=path_bytes(files.iter().map(|f|f.0.as_str()));
        let (mut raw,mut assets,mut imports)=(vec![0;n],vec![0;n],vec![0;2*n]);
        let mut counts=[0;3];
        assert!(ab_bridge::ab_index_files(&names,&rows,&mut raw,&mut assets,&mut imports,&mut vec![0;n],&mut counts).unwrap());
        raw.truncate(counts[0]as usize);
        assets.truncate(counts[1]as usize);
        imports.truncate(2*counts[2]as usize);
        let paths=assets.iter().map(|i|files[*i as usize].0.as_str()).collect();
        Self{paths,names,rows,raw,assets,imports}
    }
    fn slot(&self,order:&[u32],key:&str)->usize{
        ab_bridge::ab_file_slot(&self.names,&self.rows,order,key.as_bytes()).unwrap()as usize
    }
    fn mark<'b>(&self,names:impl Iterator<Item=&'b str>)->Vec<u32>{
        let (refs,spans)=path_bytes(names);
        let mut used=vec![0;self.assets.len()];
        assert!(ab_bridge::ab_mark_files(&self.names,&self.rows,&self.assets,&refs,&spans,&mut used).unwrap());
        used
    }
    fn notes(&self,root:&str,used:&[u32])->Vec<String>{
        let n=self.assets.len();
        let (mut spans,mut order,mut tmp)=(vec![0;2*n],vec![0;n],vec![0;n]);
        let mut write=|dst:&mut[u8]|ab_bridge::ab_notes(root.as_bytes(),&self.names,&self.rows,&self.assets,used,
            &mut spans,&mut order,&mut tmp,dst).unwrap()as usize;
        let mut dst=vec![0;write(&mut [])];
        assert_eq!(write(&mut dst),dst.len());
        order.into_iter().take_while(|i|*i!=u32::MAX).map(|i|{
            let j=2*i as usize;
            String::from_utf8(dst[spans[j]as usize..spans[j+1]as usize].to_vec()).unwrap()
        }).collect()
    }
}

struct Slots<'a,T>{index:&'a FileIndex<'a>,values:Vec<Option<T>>}
impl<'a,T> Slots<'a,T>{
    fn new(index:&'a FileIndex<'a>)->Self{
        Self{index,values:(0..index.assets.len()).map(|_|None).collect()}
    }
    fn slot(&self,key:&str)->usize{self.index.slot(&self.index.assets,key)}
    fn get(&self,key:&str)->Option<&T>{self.values.get(self.slot(key))?.as_ref()}
    fn get_mut(&mut self,key:&str)->Option<&mut T>{let i=self.slot(key);self.values.get_mut(i)?.as_mut()}
    fn insert(&mut self,key:&str,value:T){let i=self.slot(key);self.values[i]=Some(value);}
    fn keys(&self)->impl Iterator<Item=&&'a str>{self.index.paths.iter()}
    fn contains_key(&self,key:&str)->bool{self.get(key).is_some()}
}
impl<T> std::ops::Index<&str> for Slots<'_,T>{
    type Output=T;
    fn index(&self,key:&str)->&T{self.get(key).unwrap()}
}

fn image_order(images:&[crate::gltf::PictureSource])->Vec<&crate::gltf::PictureSource>{
    let (names,rows)=path_bytes(images.iter().map(|p|p.path.as_str()));
    let colour=images.iter().map(|p|p.srgb as u32).collect::<Vec<_>>();
    let mut order=vec![0;images.len()];
    let n=ab_bridge::ab_image_queue(&names,&rows,&colour,&mut order,&mut vec![0;images.len()]).unwrap();
    order[..n as usize].iter().map(|i|&images[*i as usize]).collect()
}
