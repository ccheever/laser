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
