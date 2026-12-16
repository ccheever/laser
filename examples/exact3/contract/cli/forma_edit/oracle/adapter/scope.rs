// Keep the raw and canonical spellings in encounter order. Only the
// compiler's legacy resolver still needs the published PathBuf map.
impl CompileSession {
    fn fe_scope(&self,query:Option<(&Path,&Path)>)->(Vec<PathBuf>,Vec<u32>){
        let names:Vec<_>=self.contract_overlays.iter().flat_map(|(a,b,_)|[a.clone(),b.clone()]).collect();
        let mut table=FeKeys::default();
        let mut push=|path:&Path| {
            let i=table.len();
            table.push(path.as_os_str().as_encoded_bytes(),i.try_into().unwrap());
            i
        };
        for p in &names {push(p);}
        let requested=query.map(|(k,p)|(push(k),push(p)));
        let held=self.design_overlay.as_ref().map(|(p,_)|push(p));
        let count=table.len();
        let ids=table.resolve(count,true,false);
        let (key,raw)=requested.map_or((u32::MAX,u32::MAX),|(k,p)|(ids[k],ids[p]));
        let design=held.map_or(u32::MAX,|p|ids[p]);
        let mut result=vec![0;names.len()+3];
        assert_eq!(crate::fe::cli_fe_scope(&ids[..names.len()],key,raw,design,u32::MAX,0,&mut result),Ok(result.len() as i64));
        (names,result)
    }
}
