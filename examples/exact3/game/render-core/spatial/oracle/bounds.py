"""Preserve the public panic messages and typed renderer handles."""
import re


def methods(s):
    s = s.replace('    pub(crate) fn index(self) -> usize {', '''    fn raw(self) -> k::RcBoundId {
        k::RcBoundId { renderer: self.0, owner: self.1, index: self.2 }
    }
    pub(crate) fn index(self) -> usize {''')
    s = s.replace('BoundId(owner.0, owner.1, id)', '''let raw = k::rc_spatial_bound(owner.0, owner.1, id).unwrap();
        BoundId(raw.renderer, raw.owner, raw.index)''')
    s = s.replace('initial.spatial.is_none(),',
                  'k::rc_spatial_install(true, initial.spatial.is_some()).unwrap() == 0,')
    s = s.replace('cell.is_finite() && cell > 0.0',
                  'k::rc_spatial_install(k::rc_width(cell.to_bits()).unwrap(), false).unwrap() != 1')
    s, n = re.subn(r'assert_eq!\(\s*\(id.0, id.1\),\s*\(self.renderer, self.owner\),',
                   '''assert!(
            k::rc_spatial_named(id.raw(), self.renderer, self.owner,
                self.store.spatial().map_or(0, |s| s.bounds.len() as u64)).unwrap(),''', s)
    assert n == 3
    s = s.replace('let table = self.store.spatial_mut().expect("install spatial culling");',
                  'let table = self.store.spatial_mut().expect("install spatial culling");\n        let count = table.bounds.len() as u64;')
    s = s.replace('self.store.spatial().map_or(0, |s| s.bounds.len() as u64)', 'count', 1)
    s = s.replace('id.0 == first.0 && id.1 == first.1 && (id.2 as usize) < count',
                  'k::rc_spatial_named(id.raw(), first.0, first.1, count as u64).unwrap()')
    s = s[:s.index('        Planes::new(match &pass.camera')] + """        let matrix = match &pass.camera {
            crate::frame::PassCamera::Matrix(m) => Some(m),
            _ => None,
        };
        let use_pass = k::rc_spatial_view(matrix.is_some(),
            self.fault(crate::RenderFault::CameraCullsShadows)).unwrap();
        Planes::new(if use_pass { matrix.unwrap() } else { view })
    }

""" + s[s.index('    fn filter_plans('):]
    s = s.replace('let pose = pose.admitted();', '''let mut words = [0; 10];
        assert!(k::rc_pose_admit(&geometry::pose(pose), &mut words).unwrap());
        let key = k::rc_grid_key(&s.bounds[id.index()].raw(), &words, s.grid.width.to_bits()).unwrap();
        #[cfg(debug_assertions)]
        s.grid.radii.set(s.grid.radii.get() + (key >> 32));''')
    s = s.replace('s.grid.key(s.bounds[id.2 as usize], pose)', 'key as u32')
    s = s.replace('if s.keep != enabled {', '''let mut pair = [slot.store.revision, self.epoch];
                if k::rc_spatial_keep(s.keep, enabled, &mut pair).unwrap() {''')
    s = s.replace('if let Some(s) = slot.store.spatial_mut() {\n                let mut pair = [slot.store.revision, self.epoch];',
                  'let mut pair = [slot.store.revision, self.epoch];\n            if let Some(s) = slot.store.spatial_mut() {')
    s = s.replace('slot.store.revision = slot.store.revision.wrapping_add(1);', 'slot.store.revision = pair[0];')
    return s.replace('self.epoch = self.epoch.wrapping_add(1);', 'self.epoch = pair[1];', 1)
