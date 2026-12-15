        let insets=std::array::from_fn(|i|d[60+i] as i32);
        let mut published=false;
        let mut exchange=Exchange::default();
        #[cfg(not(exact_core_no_std))]
        let mut now=recorded.map(|at|at.ms());
        #[cfg(exact_core_no_std)]
        let now:Option<f64>=None;
        let epoch=self.session.as_ref().map_or(0,|s|s.reader().epoch());
        let mut request=k::ce_viewport_clock(epoch,turn,self.session.is_some(),
            cfg!(not(exact_core_no_std)),now.is_some(),now.unwrap_or_default(),&mut exchange.0).unwrap();
        while request!=0 {
            request=match request {
                #[cfg(not(exact_core_no_std))]
                8=>{
                    now=self.read_live_now();
                    exchange.reply(now.is_some() as _,0,now.unwrap_or_default().to_bits())
                }
                #[cfg(not(exact_core_no_std))]
                9=>{
                    let session=self.session.as_mut().unwrap();
                    let by=k::ce_viewport_advance(f64::from_bits(exchange.0[8]),session.now()).unwrap();
                    if by>0. {let _=session.advance(by);}
                    exchange.accept()
                }
                #[cfg(not(exact_core_no_std))]
                10=>{
                    self.session.as_mut().unwrap().set_change_key(Some(f64::from_bits(exchange.0[8])));
                    exchange.accept()
                }
                11=>{
                    let session=self.session.as_mut().unwrap();
                    let before=session.reader().epoch();
                    let roots=&self.view.sites.roots;
                    let result=match exchange.0[4] {
                        1=>session.resize_sample(roots,next,body,points),
                        2=>session.resize_sample_using(roots,next,body,points,|t|t.set_safe_area(insets)),
                        3=>session.resize_sample_using(roots,next,body,points,|t|t.set_layout_env(env)),
                        4=>session.resize_env_sample(roots,next,body,exact_core_plan::viewport_data::Sample {
                            preferences:candidate.preferences,..exact_core_plan::viewport_data::Sample::from_env(&env)
                        },linked.then_some(env),ROUTES.then_some(geometry)),
                        5=>Ok(()),
                        _=>unreachable!()
                    };
                    published=session.reader().epoch()!=before;
                    let status=match result {
                        Ok(())=>0,
                        Err(exact_core_plan::ActionError::Core(c))=>{
                            if let CoreVerdict::Refused(RefusalCause::Fault(CoreFault::LayoutRefused(key)))=c {
                                self.log.resize_refused=Some(key);
                            }
                            2
                        }
                        Err(_)=>1
                    };
                    exchange.reply(1,status,0)
                }
                12=>{
                    #[cfg(not(exact_core_no_std))]
                    self.session.as_mut().unwrap().set_change_key(None);
                    exchange.accept()
                }
                _=>unreachable!()
            }
        }
        let error=exchange.0[6] as u32;
