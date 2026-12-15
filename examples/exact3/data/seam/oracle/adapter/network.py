def install(replace,src,adapter):
    path=src/'local_network.rs'
    original=path.read_text()
    at=original.index('impl CallOrigin {')
    path.write_text(original[:at]+(adapter/'network.rs').read_text()+'\n'+original[at:])
    def set_body(name,body,scope=''):
        replace('local_network',name,body,scope)
    set_body('word','crate::wire::word(self as u32+1,seam_k::seam_local_network_origin_name,"device wake tool action app")','impl CallOrigin {')
    set_body('word','crate::wire::word(self as u32+1,seam_k::seam_local_network_state_name,"granted prompt denied unknown")','impl State {')
    table='[State::Granted,State::Prompt,State::Denied,State::Unknown]'
    set_body('parse',table+'.get(seam_k::seam_local_network_state_parse(word.as_bytes()).unwrap().wrapping_sub(1) as usize).copied()')
    set_body('from_u8',table+'[seam_k::seam_local_network_decode(n.into()).unwrap() as usize-1]')
    set_body('to_u8','seam_k::seam_local_network_step(4,0,self as u32+1,0).unwrap() as u8')
    set_body('launch','network_run(0,prompts as u32,None::<fn()->bool>);')
    set_body('launch_once','static ONCE:std::sync::Once=std::sync::Once::new(); ONCE.call_once(||{network_run(1,0,Some(prompts));});')
    set_body('prompts','network_run(2,0,None::<fn()->bool>)!=0')
    set_body('fact',table+'[network_run(3,0,None::<fn()->bool>) as usize-1]')
    set_body('report','network_run(4,state as u32+1,None::<fn()->bool>)!=0')
