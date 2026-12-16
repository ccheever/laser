"""A subscription is the entire private part of Draw apart from its clip id."""
def install(src):
    path=src/'producer/sync.rs'
    s=path.read_text()
    a=s.index('    /// Whether this record asks for pose notifications')
    b=s.index('\n}',a)
    s=s[:a]+'    pub(crate) subscription: k::RcDrawSubscription,'+s[b:]
    for name in ('self','other'):
        s=s.replace(f'{name}.told_pose,\n            {name}.count,', f'{name}.subscription,')
    s=s.replace('told_pose: false,\n            install: None,\n            count: None,','subscription: Default::default(),')
    for old,args in [('told_pose = true','false,0'),('count = Some(n)','true,n')]:
        s=s.replace('self.'+old+';\n        self.install = Some(crate::records::install_seams);',
                    'assert!(k::rc_draw_subscribe(&mut self.subscription,'+args+').unwrap());')
    assert s.count('k::rc_draw_subscribe(')==2 and 'self.install' not in s
    path.write_text(s)
    for name in ('records','records/seams'):
        path=src/(name+'.rs')
        s=path.read_text().replace('if let Some(install) = draw.install {\n            install(self);',
            'if draw.subscription.install!=0 { crate::records::install_seams(self);')
        s=s.replace('draw.told_pose','draw.subscription.told!=0')
        s=s.replace('draw.count.is_some()', 'draw.subscription.counted!=0')
        s=s.replace('count: draw.count,','count: (draw.subscription.counted!=0).then_some(draw.subscription.count),')
        assert 'draw.install' not in s
        path.write_text(s)
