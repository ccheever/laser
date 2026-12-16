"""Wire the retained K mesh table into the spatial observer."""
from pathlib import Path


def adapter(s):
    s=s.replace('    pub bounds: Vec<Box3>,','''    mesh: Vec<k::RcSpatialMesh>,
    arrival: u32,
    #[cfg(all(test, debug_assertions))]
    pub bounds: Vec<Box3>,''')
    s=s.replace('                bounds: Vec::new(),','''                mesh: Vec::new(),
                arrival: 0,
                #[cfg(all(test, debug_assertions))]
                bounds: Vec::new(),''')
    s=s.replace('.bounds.len()', '.mesh.len()').replace('.bounds\n            .len()', '.mesh\n            .len()')
    s=s.replace('self.bounds.get(self.ids[i] as usize)','self.mesh.get(self.ids[i] as usize)')
    s=s.replace('self.grid.place(*b,','self.grid.place(Box3::decoded(b.local),')
    s=s.replace('self.bounds.push(Box3 { lo, hi });','''self.mesh.push(k::RcSpatialMesh::default());
        self.replace_mesh(id, Box3 { lo, hi });''')
    s=s.replace('&s.bounds[id.index()].raw()', '&s.mesh[id.index()].local')
    assert 'self.bounds' not in s and 's.bounds[' not in s
    return s+'\n'+Path(__file__).with_name('catalog.rs').read_text()
