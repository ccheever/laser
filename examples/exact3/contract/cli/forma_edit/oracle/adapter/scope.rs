// The compiler still requires a BTreeMap projection for resolve.rs.
// Keep the writes in encounter order until K assigns every alias.
impl CompileSession {
    fn fe_scope(&self,query:Option<(&Path,&Path)>)->(Vec<PathBuf>,Vec<u32>){
        let mut names=Vec::<PathBuf>::new();
        let mut ids=BTreeMap::<PathBuf,u32>::new();
        let mut intern=|path:&Path|*ids.entry(path.to_path_buf()).or_insert_with(||{
            let next=names.len().try_into().unwrap();
            names.push(path.to_owned());next
        });
        let keys:Vec<u32>=self.contract_overlays.iter().flat_map(|(a,b,_)|[intern(a),intern(b)]).collect();
        let (key,raw)=query.map_or((u32::MAX,u32::MAX),|(k,p)|(intern(k),intern(p)));
        let design=self.design_overlay.as_ref().map_or(u32::MAX,|(p,_)|intern(p));
        let mut result=vec![0;keys.len()+3];
        assert_eq!(crate::fe::cli_fe_scope(&keys,key,raw,design,u32::MAX,0,&mut result),Ok(result.len() as i64));
        (keys.into_iter().map(|id|names[id as usize].clone()).collect(),result)
    }
}
