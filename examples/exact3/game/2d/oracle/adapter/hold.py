from pathlib import Path
def patch(s):
    def sub(a,b,t):
        nonlocal s
        i=s.index(a)
        s=s[:i]+t+'\n'+s[s.index(b,i):]
    sub('        [\n            u32::from_le_bytes(color),','    fn find_held(','''
        let w=crate::g2::g2_hud_words(kind,u32::from_le_bytes(color),layer as u16 as u32).unwrap();
        [w as u32,(w>>32) as u32]
    }
''')

    sub('struct HeldSlot {','/// Opt-in screen-space','')
    s=s.replace('pending_views: Vec<ViewId>', 'pending_views: Vec<u32>')
    s=s.replace('held: Vec<HeldSlot>', 'held: Vec<crate::g2::G2Held>, keys: Vec<u8>')
    s=s.replace('held: Vec::new(),','held: Vec::new(), keys: Vec::new(),')
    sub('    fn find_held(', 'fn acquire_clip(', '')
    sub('    fn update_held(', '    fn base_part(', Path(__file__).with_name('hud_rows.rs').read_text())
    old="""        let old = self
            .find_held(scope, owner, slot)
            .map(|i| (self.held[i].parts, self.held[i].clip))
            .unwrap_or((0, None));"""
    assert s.count(old)==2
    s=s.replace(old,"""        let i=self.find_held(scope,owner,slot);
        let old=self.held.get(i).map(Self::old).unwrap_or_default();""")
    s=s.replace('self.update_held(scope,','self.update_held(i,scope,')
    sub('        if !self.pending_views.contains','    fn sync(&mut self, changes:',"""        self.pending_view(view,false);
    }
""")
    sub('        match slot {','    fn drain_forgotten_views(','''
        crate::g2::g2_hud_base(slot.into()).unwrap()
    }
''')
    # Discard the original drain after the base-part replacement.
    start=s.index('    fn drain_forgotten_views(',s.index('    fn base_part('))
    s=s[:start]+s[s.index('    #[allow(clippy::too_many_arguments)]',start):]
    sub('                    let mut formatted = String::with_capacity','                    self.sync_glyphs(','''
                    let indices:Vec<_>=glyphs.iter().map(|g|u32::from(g.0)).collect();
                    let mut bytes=vec![0;indices.len()];
                    assert!(crate::g2::g2_hud_number(&indices,&mut bytes).unwrap());
                    let formatted=String::from_utf8(bytes).unwrap();
''')
    return s
