pub(crate) fn recipe_bytes(args:&[String],deployment:Option<&str>,links:&str,store:Option<&str>,sources:&[String])->Vec<u8>{
    let mut fields=args.to_vec();
    fields.extend(deployment.map(str::to_owned));
    fields.push(links.to_owned());
    fields.extend(store.map(str::to_owned));
    fields.extend_from_slice(sources);
    let data=pack(&fields);
    let encode=|dst:&mut [u8]|k::mac_recipe(&data,args.len().try_into().unwrap(),sources.len().try_into().unwrap(),
        deployment.is_some(),store.is_some(),dst).unwrap();
    let mut result=vec![0;encode(&mut []) as usize];
    let n=encode(&mut result) as usize;
    assert!(n<=result.len());
    result.truncate(n);
    result
}
