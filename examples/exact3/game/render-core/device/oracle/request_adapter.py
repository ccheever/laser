"""Issue typed commands and producer callbacks in the order returned by K."""

def pipelines(s):
    def portion(start,end):
        i=s.index(start)
        return s[i:s.index(end,i)]
    images=portion('        for image in &registered.textures','        if let Some(hooks) = registered.layers')
    arrays=portion('        if let Some(hooks) = registered.layers','        let mut samplers =')
    samplers=portion('        for (binding, desc, anisotropy)','        if let Some(pixel) = pixel')
    uniform=portion('        if let Some(pixel) = pixel','        let mut geometry =')
    geometry=portion('        for registered in &mut registered.geometry','        let extra = registered')
    extra=portion('        let extra = registered','        let (layout, plain) =')
    header=portion('        let mut samplers =','        for (binding, desc, anisotropy)')
    header+=portion('        let mut geometry =','        for registered in &mut registered.geometry')
    # The hook gets one mutable loan. It cannot outlive its request.
    header+="""
        let mut hooks_pixel=pixel;
        let mut extra=None;
        let mut requests=k::rc_pipe_requests(!registered.textures.is_empty(),registered.layers.is_some(),
            !registered.samplers.is_empty(),hooks_pixel.is_some(),!registered.geometry.is_empty(),
            registered.buffers.is_some()).unwrap();
        while requests!=0 {
            match requests&15 {
"""
    for id,body in enumerate([images,arrays,samplers,uniform.replace('= pixel {','= hooks_pixel.take() {'),
                              geometry,extra.replace('let extra =','extra =')],1):
        header+='                '+str(id)+' => {\n'+''.join('            '+line+'\n' for line in body.splitlines())+'                }\n'
    header+="""
                _=>unreachable!()
            }
            requests>>=4;
        }
"""
    return s.replace(portion('        for image in &registered.textures','        let (layout, plain) ='),header)

def gpu(s):
    def cut(start,end):
        i=s.index(start)
        return s[i:s.index(end,i)]
    def change(old,new):
        nonlocal s
        assert s.count(old)==1,old
        s=s.replace(old,new)
    change('        if self.base.is_none() {','''        let layouts=[k::rc_prepare_layout(self.base.is_some(),0).unwrap(),
                     k::rc_prepare_layout(self.base.is_some(),1).unwrap()];
        if layouts[0]&0x100000!=0 {''')
    change('max_entities = max_entities.max(slot.store.entities());',
           'max_entities=k::rc_prepare_extent(max_entities,slot.store.entities()).unwrap();')
    change('            if self.made.len() == i {','''            let mut requests=k::rc_prepare_slot(i.try_into().unwrap(),self.made.len().try_into().unwrap(),
                !slot.registered.geometry.is_empty()).unwrap();
            assert_ne!(requests,0);
            if requests&15==1{
                requests>>=4;''')
    change('            for (b, mirror) in mirrors.iter_mut().enumerate() {','''            while requests!=0 {
                let request=requests&15;
                requests>>=4;
                match request{
                2..=4=>{
                let b=(request-2) as usize;
                let mirror=&mut mirrors[b];''')
    change('            let actions=k::rc_prepare_groups','            5=>{\n            let actions=k::rc_prepare_groups')
    change('whole(1, pose[now ^ 1], pose_bytes),','whole(1, pose[((layouts[now]>>4)&15) as usize-2], pose_bytes),')
    change('whole(2, pose[now], pose_bytes),','whole(2, pose[((layouts[now]>>8)&15) as usize-2], pose_bytes),')
    change('            for (n, g) in slot.registered.geometry.iter_mut().enumerate() {',
           '''            }
            6=>for (n, g) in slot.registered.geometry.iter_mut().enumerate() {''')
    change('        }\n        for (generation, buffer) in pose.into_iter().enumerate() {','''                _=>unreachable!()
                }
            }
        }
        let upload=k::rc_prepare_upload(want.0,self.fault(RenderFault::PoseUploadPerRow)).unwrap();
        for (generation, buffer) in pose.into_iter().enumerate() {''')
    change('if self.fault(RenderFault::PoseUploadPerRow) {','if upload as u32==2 {')
    change('w.upload(buffer, want.0, instances);','w.upload(buffer,(upload>>32) as u32,instances);')
    return s
