// Read-only observation of the original private fields in a scratch build.
impl TriMesh3D {
    pub fn sealed_rows(&self) -> Vec<u32> {
        let n = self.vertices.len();
        let t = self.triangles.len();
        let v = |p: V| [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()];
        let mut out = vec![
            n as u32,
            t as u32,
            self.clusters.len() as u32,
            self.nodes.len() as u32,
            self.plane_eps.to_bits(),
        ];
        out.extend(v(self.lo));
        out.extend(v(self.hi));
        out.extend(self.vertices.iter().copied().flat_map(v));
        out.extend(self.triangles.iter().flatten());
        out.extend(self.normals.iter().copied().flat_map(v));
        out.extend(self.neighbors.iter().flatten());
        let mut at = 0;
        out.push(at);
        for rows in &self.incident {
            at += rows.len() as u32;
            out.push(at);
        }
        out.extend(self.incident.iter().flatten());
        for list in [&self.clusters, &self.representatives] {
            out.extend(list);
            out.resize(out.len() + t - list.len(), 0);
        }
        out.extend(self.interior.iter().map(|&b| u32::from(b)));
        out.extend(self.spans.iter().flatten().map(|x| x.to_bits()));
        out.resize(out.len() + 2 * (t - self.spans.len()), 0);
        for node in &self.nodes {
            out.extend(v(node.lo));
            out.extend(v(node.hi));
            out.extend([node.end, node.triangle]);
        }
        out.resize(out.len() + 8 * (2 * t - self.nodes.len()), 0);
        out.extend(self.triangle_clusters());
        out
    }
}

impl TriMesh3D {
    // Each sealed table contributes the final face in saved ordinal order.
    pub fn probe_features(&self) {
        let i = self.triangles.len() - 1;
        let cluster = self.triangle_clusters()[i] as usize;
        let (origin, normal) = self.plane(cluster);
        let tri = self.triangles[i].map(|id| self.vertices[id as usize]);
        let q = V::new(0.25, -1.5, 0.375);
        let mut words = vec![];
        for v in [origin, normal] {
            words.extend([v.x.to_bits(), v.y.to_bits(), v.z.to_bits()]);
        }
        for dir in [q, -q] {
            let support = self.support_plane(cluster, dir.into()).to_bits();
            words.extend([support as u32, (support>>32) as u32]);
        }
        for j in 0..3 {
            words.push(u32::from(self.concave(i,j)));
        }
        words.push(u32::from(holds(tri, self.normals[i], q)));
        for f in 0..7 {
            words.push(self.canonical(cluster, (i*7+f) as u32));
            words.push(u32::from(admits(self, i, f, origin, q)));
        }
        words.push(self.canonical(cluster, u32::MAX));
        print!("feature");
        for w in words { print!(" {w:08x}"); }
        println!();
    }
}
