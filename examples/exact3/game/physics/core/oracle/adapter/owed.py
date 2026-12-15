from .settings import replace
def overlay(src):
    p=src/'lib.rs'
    code=p.read_text()
    fields="active_gathers stamped_slots joint_visits constraint_rows written_rows published_events".split()
    def pack(name,obj):
        return name+'{'+','.join(f'{f}:{obj}.{f}' for f in fields)+'}'
    code=code.replace('Cell<Work>', 'Cell<ffi::PcWork>')
    code=code.replace("Debug, Default, Eq, PartialEq)]","Debug, Eq, PartialEq)]",1)
    code+="impl Default for Work {fn default()->Self{let v=ffi::pc_work_empty().unwrap();"+pack("Work","v")+"}}"
    code=replace(code,'pub fn bump(','''
        let enabled=ffi::pc_work_request(cfg!(debug_assertions)).unwrap();
        if enabled {
            #[cfg(debug_assertions)] let mut cell=self.0.get();
            #[cfg(not(debug_assertions))] let mut cell=ffi::pc_work_empty().unwrap();
            let mut value='''+pack('Work','cell')+''';
            _update(&mut value);
            ffi::pc_work_bump(enabled,&'''+pack('ffi::PcWork','value')+''',&mut cell).unwrap();
            #[cfg(debug_assertions)] self.0.set(cell);
        }''')
    code=replace(code,'pub fn take(','''
        #[cfg(debug_assertions)] let mut cell=self.0.get();
        #[cfg(not(debug_assertions))] let mut cell=ffi::PcWork::default();
        let v=ffi::pc_work_take(cfg!(debug_assertions),&mut cell).unwrap();
        #[cfg(debug_assertions)] self.0.set(cell);
        '''+pack('Work','v'))
    p.write_text(code+'\n#[doc(hidden)] pub use pc_bridge::ffi as pc_abi;\n')
    p=src/'owed.rs'
    code=p.read_text()
    code=replace(code,'pub fn read_saved(','''
        use exact_game_core::data::DecodeError;
        let base=r.position();
        let mut ids=vec![];
        let mut answer=crate::ffi::pc_read_saved(r.rest(),&mut ids).unwrap();
        if answer.code==5{
            ids.resize((answer.edited+answer.targeted) as usize,0);
            answer=crate::ffi::pc_read_saved(r.rest(),&mut ids).unwrap();
        }
        r.take(answer.pos as usize)?;
        let at=base+answer.at as usize;
        match answer.code{
            0=>{let targeted=ids.split_off(answer.edited as usize);Ok(Owed{fresh:answer.fresh,edited:ids,targeted})},
            1=>Err(DecodeError::End{at}),
            n=>Err(DecodeError::Invalid{at,what:["","","a bool","a count within the bytes","a physics layout version this reader knows"][n as usize]}),
        }''')
    args='u32::try_from(std::mem::size_of::<Self>()).unwrap(),u32::try_from(self.edited.len()).unwrap(),u32::try_from(self.targeted.len()).unwrap()'
    code=replace(code,'pub fn retained(',f'crate::ffi::pc_retained({args}).unwrap()')
    code=replace(code,'fn checkpoint_cost(','''let v=&self.owed;
        exact_game_core::Cost::Bytes($crate::pc_abi::pc_checkpoint_cost(u32::try_from(std::mem::size_of::<$crate::Owed>()).unwrap(),v.fresh,u32::try_from(v.edited.len()).unwrap(),u32::try_from(v.targeted.len()).unwrap()).unwrap())''')
    code=replace(code,'fn save(','''let v=&self.owed;
        let mut data=vec![0;$crate::pc_abi::pc_owed_space(v.fresh,u32::try_from(v.edited.len()).unwrap(),u32::try_from(v.targeted.len()).unwrap()).unwrap() as usize];
        let n=$crate::pc_abi::pc_save(v.fresh,&v.edited,&v.targeted,&mut data).unwrap();
        w.raw(&data[..n as usize]);''')
    code=replace(code,'fn settle_unopened(','''
        let action=$crate::pc_abi::pc_tier_boundary(1,self.initialised,self.reopened,false,false,false).unwrap();
        self.reopened=action.reopened;
        if action.invalidate{self.invalidate();}
        if action.clear{self.owed=$crate::Owed::default();}''')
    code=replace(code,'fn boundary(','''
        let tier=capability.as_any_mut().downcast_mut::<$tier>().unwrap();
        let ready=tier.initialised||<$tier as $crate::Tier>::initialised(w);
        let accepted=$crate::pc_abi::pc_owed_accept_request(ready,tier.reopened,tier.owed.fresh).unwrap()&&w.resource::<$crate::SolverDiagnostics>().accepted_settings.is_some();
        let action=$crate::pc_abi::pc_tier_boundary(0,tier.initialised,tier.reopened,ready,accepted,tier.owed.fresh).unwrap();
        tier.initialised=action.initialised;
        tier.reopened=action.reopened;
        if action.invalidate{tier.invalidate();}
        if action.owe{
            let mut owed=std::mem::take(&mut tier.owed);
            if action.reopen{$crate::Tier::reopen(tier,w,std::mem::take(&mut owed));}
            $crate::Tier::owe(tier,w,&mut owed);
            tier.owed=owed;
        }''')
    resources='Limits PhysicsConfig RebuildState SolverDiagnostics PublishedContacts Impacts TouchingSet BaselineTouchingSet G M I'.split()
    probes=''.join(f'{i}=>w.try_resource::<{name}>().is_some(),' for i,name in enumerate(resources))
    code=replace(code,'pub fn initialised<','''
        use crate::*;
        let mut bits=0;
        let mut missing=false;
        loop{
            let id=crate::ffi::pc_resource_request(bits,missing).unwrap();
            let found=match id{'''+probes+'''11=>return true,12=>return false,_=>unreachable!()};
            missing=!found;
            bits|=u32::from(found)<<id;
        }''')
    code=replace(code,'fn checkpoint(','''
        let v=&self.owed;
        match $crate::pc_abi::pc_owed_space(v.fresh,u32::try_from(v.edited.len()).unwrap(),u32::try_from(v.targeted.len()).unwrap()).unwrap(){
            0=>Box::new(()), _=>Box::new(v.clone())
        }''')
    code=replace(code,'fn restore(','''
        let slot=checkpoint.downcast_ref::<$crate::Owed>();
        let owed=match $crate::pc_abi::pc_owed_restore(checkpoint.is::<()>(),slot.is_some()).unwrap(){
            0=>$crate::Owed::default(),1=>slot.unwrap().clone(),_=>panic!("a tier's checkpoint holds its owed record")
        };
        let r=$crate::pc_abi::pc_tier_boundary(2,self.initialised,self.reopened,false,false,owed.fresh).unwrap();
        self.last=Default::default();
        self.owed=owed;
        self.reopened=r.reopened;
        self.initialised=r.initialised;''')
    code=replace(code,'fn load(','''
        let action=$crate::pc_abi::pc_tier_boundary(3,self.initialised,self.reopened,false,false,false).unwrap();
        if action.invalidate{self.invalidate();}
        self.owed=$crate::read_saved(r)?;
        self.reopened=action.reopened;
        self.initialised=action.initialised;
        Ok(())''')
    p.write_text(code)
