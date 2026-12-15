def patch(data,replace):
    data=data.replace('        let manager = NonNull::new(manager).ok_or("Acquire the Android thermal service.")?;', '''        let manager=NonNull::new(manager);
        if ash::ash_manager(manager.is_some(),false,0).unwrap()==0 {
            return Err("Acquire the Android thermal service.".into())
        }
        let manager=manager.unwrap();''')
    data=data.replace('        if code != 0 {','        if ash::ash_manager(true,true,code).unwrap()==2 {')
    data=data.replace('''                match start.try_recv() {
                    Ok(()) => {''','''                let status=match start.try_recv(){
                    Ok(())=>0,
                    Err(mpsc::TryRecvError::Disconnected)=>1,
                    Err(mpsc::TryRecvError::Empty)=>2
                };
                let mut action=ash::ash_park(status,false,false).unwrap();
                if action==2 {
                    action=ash::ash_park(status,true,frame.cancel_startup_or_release_ended()).unwrap();
                }
                match action {
                    1=>{''')
    data=replace(data,'                    Err(mpsc::TryRecvError::Disconnected) => return,','                }\n            }\n        })','''                    0=>return,
                    3=>thread::park(),
                    _=>unreachable!()
''')
    data=replace(data,'                let registration = match register() {','            })\n            .map_err(|error| format!("Start the Android thermal worker', '''                let stopped=||closed.try_recv()!=Err(mpsc::TryRecvError::Empty);
                let registration=match register() {
                    Ok(value)=>value,
                    Err(reason)=>{
                        drop(start);
                        if ash::ash_worker(0,stopped(),false,false).unwrap()==1 {report(Err(reason))}
                        return
                    }
                };
                let stop=stopped();
                let live=!stop && registration.main().is_some_and(|main|!main.is_closed());
                if ash::ash_worker(0,stop,live,true).unwrap()==0 {drop(start);return}
                let initial=registration.initial();
                let stop=stopped();
                let main=if stop {None} else {registration.main()};
                let live=main.as_ref().is_some_and(|main|initial.is_ok() || !main.is_closed());
                let mut request=ash::ash_worker(1,stop,live,initial.is_ok()).unwrap();
                if request==3 {
                    let claimed=main.as_ref().unwrap().claim_product_start(before_start_claim);
                    request=ash::ash_worker(2,false,claimed,true).unwrap();
                }
                drop(main);
                let result=match request {
                    0=>{drop(start);return},
                    1=>{drop(start);initial},
                    4=>start(),
                    _=>unreachable!()
                };
                match ash::ash_worker(3,false,true,result.is_ok()).unwrap() {
                    5=>{let _=closed.recv();},
                    1=>report(result),
                    _=>unreachable!()
                }
''')
    return data
