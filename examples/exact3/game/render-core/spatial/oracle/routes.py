"""Borrow the actual registration and each plan's mutable batch range."""

def install(s):
    s=s.replace('fn bound(&mut self, owner: (u64, u32), lo: Vec3, hi: Vec3) -> BoundId {',
                'fn append_bound(&mut self, lo: Vec3, hi: Vec3) -> u32 {')
    s=s.replace('''let raw = k::rc_spatial_bound(owner.0, owner.1, id).unwrap();
        BoundId(raw.renderer, raw.owner, raw.index)''','id')
    s=s.replace('        self.registered\n            .initial',
                '        let index = self.registered\n            .initial',1)
    s=s.replace('.bound((self.registered.renderer, self.registered.owner), lo, hi)',
                '''.append_bound(lo, hi);
        let raw = k::rc_spatial_registered(self.registered.header, index).unwrap();
        BoundId(raw.renderer, raw.owner, raw.index)''')
    s=s.replace('        self.store\n            .spatial_mut()', '        let index = self.store\n            .spatial_mut()',1)
    s=s.replace('.bound((self.renderer, self.owner), lo, hi)',
                '''.append_bound(lo, hi);
        let raw = k::rc_spatial_bound(self.renderer, self.owner, index).unwrap();
        BoundId(raw.renderer, raw.owner, raw.index)''')
    s=s.replace('let edge=k::rc_rebind(table.ids[i as usize],id).unwrap();',
                '''let edge=k::rc_spatial_reassign(&mut table.ids,i,id).unwrap();
        assert_ne!(edge,4);''').replace('            table.ids[i as usize] = id;\n','')
    begin=s.index('                if store.spatial().is_some_and')
    end=s.index('            }\n        }\n    }',begin)
    s=s[:begin]+'''                let observer = store.spatial();
                for page in plan.batches.chunks_mut(u32::MAX as usize) {
                    let range = k::RcPlan {
                        producer: plan.producer.try_into().unwrap(),
                        batches: 0, count: page.len() as u32,
                    };
                    let selected = k::rc_spatial_batches(range, observer.is_some(),
                        observer.is_some_and(|s| s.keep)).unwrap();
                    let start = selected.batches as usize;
                    for batch in &mut page[start..start + selected.count as usize] {
                        store.filter_spans(&mut batch.spans, &planes);
                    }
                }
''' + s[end:]
    assert 'owner.0' not in s and s.count('let index = self.')>=2
    return s
