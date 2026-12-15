def push(raw):
    a=raw.index("            let floor =")
    b=raw.index("                catchup = st.cold_catchup_frames();",a)
    raw=raw[:a]+"""
            let history:Vec<_>=st.history.iter().map(|item|item.seq).collect();
            let present=client_epoch.is_some() as u32 + 2*client_skeleton_id.is_some() as u32;
            let from=ss_bindings::ffi::ss_push_resume(ch_epoch,st.skeleton_id,st.latest_seq,
                client_epoch.unwrap_or_default(),client_skeleton_id.unwrap_or_default(),client_last_seq,present,&history).unwrap();
            if from!=65 {
                for entry in st.history.iter().skip(from as usize){
                    catchup.push(entry.wire_framed.clone());
                }
            } else {
""" +raw[b:]
    a=raw.index("        if let Some(delta) = latest_delta")
    b=raw.index("        let deltas = session.checkpoint_deltas",a)
    raw=raw[:a]+"""
        let present=client_epoch.is_some() as u32 + 2*client_skeleton_id.is_some() as u32
            +4*client_last_seq.is_some() as u32 + 8*latest_delta.is_some() as u32;
        if ss_bindings::ffi::ss_push_shortcut(st.epoch,compiled.skeleton_id,st.latest_seq,
            client_epoch.unwrap_or_default(),client_skeleton_id.unwrap_or_default(),
            client_last_seq.unwrap_or_default(),present).unwrap(){
            return Some((st.epoch,compiled.encode_delta_stream(latest_delta.unwrap())));
        }
""" +raw[b:]
    raw=raw.replace("epoch: epoch.max(1)","epoch: ss_bindings::ffi::ss_push_hub_with_epoch(epoch).unwrap()")
    a=raw.index("        if decoded_skel")
    b=raw.index("        for (slot_idx, val) in patches",a)
    raw=raw[:a]+"""
        let wire_framed=encode_stream_frame(delta_frame);
        let mut map=self.channels.lock().unwrap();
        let Some(st)=map.get_mut(channel) else {return false};
        if !ss_bindings::ffi::ss_push_publish_delta(delta_frame,skeleton_id,seq,
            st.skeleton_id,st.latest_seq,st.session.is_some(),st.has_skeleton).unwrap(){return false}
""" +raw[b:]
    return raw.replace("skeleton_id: decoded_skel","skeleton_id: _").replace("seq: decoded_seq","seq: _")
