        let mut job=[0;3];
        let mut done=0;
        let mut failure=None;
        let mut worker=None;
        let mut inputs=None;
        let mut carrier=None;
        let mut holder=None;
        let mut starts_seen=Some(starts_seen);
        let mut lease_device=Some(lease_device);
        let mut endpoint=Some(endpoint);
        let mut random=[0;32];
        let mut key=[0;64];
        let mut product=None;
        let mut device=None;
        let mut socket=None;
        let mut design=None;
        let out=root.join(session);
        let lease=out.join("lease.json");
        let mut occupied=false;
        loop {
            done=k::ios_setup(&mut job,done,failure.is_none(),occupied).unwrap();
            let result:Result<(),String>=(||{
                match done {
                    1=>exact_session_host::stage::advance(root,"bundle assembly")?,
                    2=>worker=checked(Resident::preflight(session,app))?,
                    3=>inputs=Some(edit::CompilerInputs::read(app)?),
                    4=>carrier=worker.take().map(|program|{
                        let starts=Box::new(move || std::process::Command::new(&program));
                        carrier::Carrier::new(starts,starts_seen.take().unwrap())
                    }),
                    5=>holder=Some(exact_session_host::lease::Holder::current(session,app)?),
                    6=>{
                        checked(fs::File::open("/dev/urandom").and_then(|mut f|f.read_exact(&mut random)))?;
                        assert_eq!(k::ios_key(&random,&mut key).unwrap(),64)
                    }
                    7=>product=Some(checked(Resident::launch_with(session,&out,app,|name|{
                        exact_session_host::stage::advance(root,name).map_err(Into::into)
                    }))?),
                    8=>inputs.as_ref().unwrap().check(&out.join("source"))?,
                    9=>exact_session_host::stage::advance(root,"simulator lease")?,
                    10=>device=Some(lease_device.take().unwrap()(holder.take().unwrap(),
                            &product.as_ref().unwrap().identifier,&mut |name|{
                                exact_session_host::stage::advance(root,name)
                            })?),
                    11=>exact_apple_tool::simulator::record_lease(&lease,session,Some(&device.as_ref().unwrap().id))?,
                    12=>{
                        let path=endpoint.take().unwrap()();
                        occupied=path.exists();
                        socket=Some(path);
                    }
                    13=>exact_session_host::stage::advance(root,"install")?,
                    14=>checked(device.as_mut().unwrap().install(product.as_ref().unwrap()))?,
                    15=>design=Some(exact_session_host::revision(app)?),
                    16=>drop(device.take()),
                    17=>{let _=fs::remove_file(&lease);}
                    18|19=>{},
                    _=>unreachable!()
                }
                Ok(())
            })();
            if let Err(error)=result {failure=Some(error)}
            if done==18 {break}
            if done==19 {
                return Err(failure.unwrap_or_else(||format!("socket {} already exists; inspect its lease",
                    socket.unwrap().display())))
            }
        }
        let device=device.unwrap();
        let product=product.unwrap();
        let socket=socket.unwrap();
        let design=design.unwrap();
        let compiler_inputs=inputs.unwrap();
        let draft_key=String::from_utf8(key.to_vec()).unwrap();
