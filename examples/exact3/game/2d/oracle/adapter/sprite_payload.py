def patch(src):
    p=src/'sync.rs'
    s=p.read_text()
    def sub(a,b,t):
        nonlocal s
        i=s.index(a)
        s=s[:i]+t+'\n'+s[s.index(b,i):]
    sub('                    (words[1] & FLAG_ORDER_Y)','                ),','''
                    crate::g2::g2_by_pose(words[1],has_fault(faults,Fault2d::FullResort),
                        has_fault(faults,Fault2d::OwnerPoseNotifications)).unwrap(),''')
    sub('        let (uv, sample, picture) = placed','        let payload = Self::upsert(out, held, &bytes);','''
        let plan=crate::g2::g2_sprite_effects(placed.is_some(),pending.is_some(),extras.is_some(),extra).unwrap();
        let fallback=if plan&1!=0 {self.layers.map_or(13,|l|l.picture_word(region))}else{0};
        let factor=if plan&4!=0 {extras.unwrap().parallax(s.layer,self.faults()).to_bits()}else{extra};
        let input=[s.size.x.to_bits(),s.size.y.to_bits(),pivot.x.to_bits(),pivot.y.to_bits(),
                   offset.x.to_bits(),offset.y.to_bits(),factor];
        let reply=placed.map(|(uv,sample,picture)| {
            let [a,b,c,d]=uv.map(f32::to_bits);
            [a,b,c,d,u32::from_le_bytes(sample),picture]
        });
        let mut words=[0;13];
        assert!(crate::g2::g2_sprite_payload(&input,reply.as_ref().map_or(&[][..],|r|&r[..]),fallback,
            cfg!(debug_assertions),&mut words).unwrap());
        let picture=words[12];
        let mut bytes=[0;PAYLOAD];
        assert!(crate::g2::g2_encode_payload(&words[..12],&mut bytes).unwrap());''')
    s=s.replace('if let Some(pending) = pending.filter(|_| placed.is_none()) {','if plan&2!=0 {let pending=pending.unwrap();')
    sub('        let mut sort = self.sort_key(s.blend','        let words = [','''
        let sort=crate::g2::g2_sprite_batch(self.sort_key(s.blend,s.layer,s.order,y),picture,
            self.fault(Fault2d::BatchPerBinding)).unwrap();''')
    p.write_text(s)
