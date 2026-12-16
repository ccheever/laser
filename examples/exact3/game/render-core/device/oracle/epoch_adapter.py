"""Lend the renderer's epoch. Forward the handle parts to the device adapter."""

def install(src):
    p=src/'gpu.rs'
    s=p.read_text()
    assert 'pub const HANDLE_BASE: u32 = 1 << 20;' in s
    i=s.index('    generation: u32,\n',s.index('pub(crate) struct Gpu {'))
    j=s.index('    /// Layer writes',i)
    s=s[:i]+'''    epoch: crate::rc_native::RcDeviceEpoch,
'''+s[j:]
    def change(old,new):
        nonlocal s
        assert s.count(old)==1,old
        s=s.replace(old,new)
    change('cfg!(debug_assertions) && self.faults & (1 << fault as u32) != 0',
           '''crate::rc_native::rc_fault_active(self.faults as u64,(self.faults>>64) as u64,
            fault as u32,cfg!(debug_assertions)).unwrap()''')
    change('gpu.eager_pipelines = self.eager_pipelines;', '''let flags=crate::rc_native::rc_device_policy(true,
            self.eager_pipelines,self.zero_base.state.enabled!=0,cfg!(target_abi="sim")).unwrap();
        gpu.eager_pipelines=flags&1!=0;''')
    change('gpu.zero_base.set_enabled(self.zero_base.state.enabled != 0);','gpu.zero_base.set_enabled(flags&2!=0);')
    change('target_format: Format) -> Gpu {','''target_format: Format) -> Gpu {
        let flags=crate::rc_native::rc_device_policy(false,false,false,cfg!(target_abi="sim")).unwrap();''')
    change('eager_pipelines: false,','eager_pipelines: flags&1!=0,')
    change('zero_base::ZeroBase::for_target(),','zero_base::ZeroBase::for_target(flags&2!=0),')
    change('    next: u32,\n','')
    change('            next: HANDLE_BASE,\n','')
    change('            generation,\n            newest: generation,',
           '            epoch: crate::rc_native::rc_device_epoch(generation).unwrap(),')
    change('gpu.newest = self.newest.max(generation);','''gpu.epoch=self.epoch;
        crate::rc_native::rc_device_restore(&mut gpu.epoch,generation).unwrap();''')
    change('&mut self.next),self.generation','&mut self.epoch.next),self.epoch.current')
    i=s.index('        if !matches!(format,',s.index('pub fn rebuild_for('))
    j=s.index('        self.rebuild(generation);',i)
    s=s[:i]+'''        match crate::rc_native::rc_device_retarget(self.gpu.epoch,generation,
            format==Format::Rgba8Unorm,format==Format::Bgra8Unorm,
            self.fault(RenderFault::RetargetInPlace)).unwrap() {
            1=>return Err(format!(
                "unsupported game target format {format:?}; fix: use Rgba8Unorm or Bgra8Unorm"
            )),
            2=>return Err(format!(
                "generation {generation} is no later than {}; fix: rebuild_for a new generation",
                self.gpu.epoch.newest
            )),
            0=>(),
            _=>unreachable!()
        }
'''+s[j:]
    p.write_text(s)
