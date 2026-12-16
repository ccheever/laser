"""Install the K owner, queue and frame commands on typed renderer loans."""
from pathlib import Path
here=Path(__file__).resolve().parent

def motion(s):
    s=s[:s.index('fn insert<T:')]+(here/'keys.rs').read_text()+s[s.index('fn host_key('):]
    s=s[:s.index('    fn row(&mut self,')]+(here/'table.rs').read_text()+s[s.index('        for (owner, look) in c.of::<crate::ModelLook>() {\n            if look.is_none()'):]
    for before,after in [
        ('p.playing.binary_search(&i).is_ok()', 'k::g3_playing_find(p.play_index,&p.playing,i as u32).unwrap()'),
        ('self.rows.binary_search_by(|s| s.key.cmp(key))','index(&self.rows,key)'),
        ('self.hosts.binary_search_by(|h| h.key.cmp(&key))','index(&self.hosts,&key)'),
        ('self.hosts.binary_search_by(|h| h.key.cmp(key))','index(&self.hosts,key)'),
        ('self.hosts.binary_search_by(|h|h.key.cmp(key))','index(&self.hosts,key)'),
        ('self.hosts.binary_search_by(|h|h.key.cmp(&host))','index(&self.hosts,&host)'),
        ('self.moving.binary_search(key)','index(&self.moving,key)'),
        ('self.blended.binary_search(&m.handle)','index(&self.blended,&m.handle)'),
        ('self.geometry.binary_search_by_key(&handle, |s| s.0)','index(&self.geometry,&handle)'),
        ('self.playing.retain(|k| k != key);','erase(&mut self.playing,key);'),
        ('self.fresh_hosts.retain(|k| k != key);','erase(&mut self.fresh_hosts,key);'),
        ('self.blended.retain(|h| *h != handle);','erase(&mut self.blended,&handle);'),
        ('key.0.is_none_or(|id| id == view.id)','visible(key.0,view.id)'),
        ('if self.hosts[at].children.is_empty() {','if k::g3_socket_host(true,false,false,self.hosts[at].children.len() as u32).unwrap()==1 {'),
        ('if active {','if k::g3_socket_host(true,true,active,self.hosts[h].children.len() as u32).unwrap()&4!=0 {'),
        ('.filter(|h| h.model == Some(handle))','.filter(|h| same(h.model,handle))'),
        ('.filter(|s| s.key.0 == out.view())','.filter(|s| k::g3_socket_visible(scope_id(s.key.0),scope_id(out.view()),true).unwrap())'),
        ('self.views.retain(|v| v.id != view);','self.views.retain(|v| !k::g3_socket_visible(scope_id(Some(v.id)),scope_id(Some(view)),true).unwrap());')
    ]:
        assert before in s,before
        s=s.replace(before,after)
    i=s.index('        let record = exact_game_asset::model::ModelRecord::read')
    s=s[:i]+'''        let mode=k::g3_socket_open(&bytes).unwrap();
        assert!(mode<=1);
        let blended=mode==1;
'''+s[s.index('        if blended {',i):]
    i=s.index('                if p.find(row.key.0')
    s=s[:i]+'''                let model=p.find(row.key.0,&row.key.1).map(|i|p.models[p.instances[i].as_ref().unwrap().model].handle);
                if same(model,handle) {
'''+s[s.index('                    insert(&mut self.pending, row.key.clone());',i):]
    i=s.index('        r.frame_buffer(')
    s=s[:i]+'''        let cmd=k::g3_socket_write(self.palettes.borrow().capacity,0,true,false,false).unwrap();
        assert_eq!(cmd.detail,1);
        r.frame_buffer(cmd.remaining as _,cmd.completed,exact_gpu_device::Stages::Vertex);
    }
'''+s[s.index('    fn pipeline(',i):]
    i=s.index('        let vertex = match')
    s=s[:i]+'''        let vertex=match k::g3_socket_pipeline(p.vertex.as_bytes(),false,false).unwrap(){
            1=>"socket_vertex",2=>"socket_missing_vertex",3=>"socket_stand_vertex",_=>return original
        };
'''+s[s.index('        {\n            let mut socket = p;',i):]
    i=s.index('        if animated != original {')
    s=s[:i]+'''        let mapped=self.pipelines.iter().find(|p|p.0==original);
        match k::g3_socket_pipeline(&[],animated!=original,mapped.is_some()).unwrap(){
            4=>animated,5=>mapped.unwrap().1,_=>original,
        }
    }
'''+s[s.index('    #[cfg(not(exact_baked_shaders))]',i):]
    old="""self.palettes.borrow_mut().socket_retained = [self.hosts.len(), self.moving.len()];
            self.palettes.borrow_mut().work.socket_pending = self.pending.len() as u64;"""
    assert s.count(old)==1
    return s.replace(old,"""assert!(k::g3_motion_retained(&mut self.palettes.borrow_mut().book,
                self.hosts.len().try_into().unwrap(), self.moving.len().try_into().unwrap(),
                self.pending.len().try_into().unwrap()).unwrap());""")

def drawing(s):
    s=s[:s.index('pub(super) fn frame')]+(here/'frame.rs').read_text()+s[s.index('pub(super) fn report'):]
    s=s[:s.index('    let bytes = &s.geometry')]+'''    let bytes=&s.geometry[index(&s.geometry,&handle).ok()?].1;
    let mut camera=[0u32;26];
    camera[..16].copy_from_slice(&view.matrix().map(f32::to_bits));
    camera[16..20].copy_from_slice(&view.viewport());
    let mut bounds=[0.;5];
    match k::g3_socket_project(bytes,part as u32,matrix.0.as_flattened(),&camera,&mut bounds).unwrap(){
        0=>Some(Some(Placed::new(bounds[..4].try_into().unwrap(),bounds[4]))),
        1=>Some(None),_=>None
    }
}
'''
    return s
