def push(raw):
    a=raw.index("            let floor =")
    b=raw.index("        st.subscribers.push(tx);",a)
    raw=raw[:a]+"""
            catchup=st.log.replay(ch_epoch,client_epoch,client_skeleton_id,client_last_seq)
                .unwrap_or_else(||st.cold_catchup_frames());
        }
"""+raw[b:]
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
    raw=raw.replace("skeleton_id: decoded_skel","skeleton_id: _").replace("seq: decoded_seq","seq: _")
    raw=raw[:raw.index("struct DeltaEntry")].rsplit("#[derive",1)[0]+raw[raw.index("struct ChannelState"):]
    raw=raw.replace("unattached_overrides: BTreeMap<u16, ScalarValue>,","").replace("unattached_overrides: BTreeMap::new(),","")
    raw=raw.replace("history: VecDeque<DeltaEntry>,","log: ChannelReplay,").replace("history: VecDeque::new(),","log: ChannelReplay::new(),")
    raw=raw.replace("latest_seq: u64,","").replace("latest_seq: 0,","")
    for _ in range(2):
        a=raw.index("        if st.history.len()")
        b=raw.index("        st.broadcast",a)
        raw=raw[:a]+"        st.log.record(seq,&wire_framed);\n"+raw[b:]
    raw=raw.replace("st.latest_seq = seq;","st.log.reset(st.skeleton_id,seq);").replace("st.latest_seq","st.log.ring[2]")
    a=raw.index("        } else if !self.unattached_overrides")
    b=raw.index("        catchup.push(self.done_framed",a)
    raw=raw[:a]+"        } else { catchup.extend(self.log.checkpoint()); }\n"+raw[b:]
    a=raw.index("        for (slot_idx, val) in patches")
    b=raw.index("        st.log.record",a)
    raw=raw[:a]+"        st.log.merge(patches);\n"+raw[b:]
    for salt in ("skel_id","skeleton_id"):
        a=raw.index("        let next_epoch = match map.get(channel)")
        b=raw.index("        let mut st = ChannelState::new",a)
        raw=raw[:a]+"""
        let prev=map.get(channel);
        let old=prev.map_or(0,|st|st.epoch);
        let next_epoch=push_ffi::ss_push_epoch(self.epoch,old,mint_nonzero_epoch(old ^ """+salt+"""),prev.is_some_and(|s|s.has_skeleton)).unwrap();
"""+raw[b:]
    a=raw.index("        self.subscribers")
    b=raw.index("    }\n",raw.index("            });",a))
    raw=raw[:a]+"        self.subscribers.dispatch(wire_framed);\n"+raw[b:]
    raw=raw.replace("subscribers: Vec<SyncSender<Vec<u8>>>","subscribers: Listeners").replace("subscribers: Vec::new()","subscribers: Listeners::default()")
    raw=raw.replace("Mutex<BTreeMap<String, ChannelState>>","Mutex<Channels>").replace("Mutex::new(BTreeMap::new())","Mutex::new(Channels::new())")
    raw=raw.replace("map.insert(channel.to_owned(), st);","map.enter(channel, Some(st), self.epoch);")
    a=raw.index("        let st = map\n            .entry(")
    b=raw.index("        let ch_epoch",a)
    raw=raw[:a]+"        let st=map.enter(channel,None,self.epoch);\n"+raw[b:]
    return raw
