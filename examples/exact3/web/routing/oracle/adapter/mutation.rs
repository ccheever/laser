    let mut data=String::new();
    let ends:Vec<u32>=params.into_iter().map(|name|{
        data.push_str(name);
        data.len().try_into().unwrap()
    }).collect();
    let method=plan.str(f.method).as_bytes();
    let url=plan.str(f.url).as_bytes();
    let mut scratch=vec![0;6*data.len().max(method.len()).max(url.len())+2];
    k::write("mutation_request",256+data.len()+ends.len()*64,|dst|{
        k::web_mutation_request(method,url,data.as_bytes(),&ends,
            (!plan.str(f.body).is_empty()) as u8,&mut scratch,dst)
    }).map_err(|n|format!("unexpected request format status {n}"))
