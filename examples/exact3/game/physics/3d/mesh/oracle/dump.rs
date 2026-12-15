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
    pub fn probe_features(&self, label: &str) {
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
        let wide = |words: &mut Vec<u32>, x: f64| {
            let bits = x.to_bits();
            words.extend([bits as u32, (bits >> 32) as u32]);
        };
        let xyz = |words: &mut Vec<u32>, p: V| {
            words.extend([p.x.to_bits(),p.y.to_bits(),p.z.to_bits()]);
        };
        // Compare returned triangle coordinates and visit order, including a
        // request which can prune the root and one which reaches every leaf.
        let g = Geometry { kind: Kind::Empty, centre: V::new(-0.25,0.5,0.125), axes: [V::Y,-V::X,V::Z] };
        let at = Pose {
            translation: V::new(0.25,-0.125,1.),
            rotation: exact_game_math::Quat { x: 0., y: 0., z: 0.6, w: 0.8 },
            scale: V::ONE,
        };
        for radius in [0.75, 1e10] {
            let request = Aabb { min: -V::ONE*radius, max: V::ONE*radius };
            let mut points=Vec::new();
            self.query_triangles(&g,at,request,|tri| points.extend(tri));
            words.push(points.len() as u32/3);
            for point in points {
                for x in point.0 { wide(&mut words,x); }
            }
        }
        let area = self.bounds(&g, cluster, 0.03125);
        xyz(&mut words,area.min);
        xyz(&mut words,area.max);
        for v in [V::ZERO,area.max,V::ONE*3.0] {
            words.push(self.intersects(&g,cluster,Aabb{min:v,max:v},0.03125) as u32);
        }
        let mut regions=vec![];
        if tri.iter().all(|p| p.length_squared()<=1e10) {
            regions.extend([q, -q, origin, tri[0], tri[1], tri[2], V::new(0.5,0.5,0.25)]);
        }
        if label=="touch" {
            regions.push(V::new(-f32::from_bits(0x5f7fffff),-4503599627370496.,0.));
            regions.push(V::splat(-1e25));
        }
        if label=="negative_zero" { regions.push(V::new(-0.,-1.,-1.)); }
        if label=="negative_ratio" { regions.push(V::new(f32::from_bits(1),-1.,-1.)); }
        words.push(regions.len() as u32);
        for p in regions {
            let (v,f)=region(tri,self.normals[i],p);
            xyz(&mut words,p);
            xyz(&mut words,v);
            words.push(f as u32);
        }
        let mut paths=vec![];
        if label=="crease" {
            for (x,y,z,dx,dy,dz) in [
                (0.25,-0.5,1.,0.,1.,-1.), (0.25,-0.5,1.,0.,0.5,-1.),
                (0.25,-0.5,1.,0.,0.51,-1.), (0.25,-0.5,1.,0.,0.52,-1.),
                (0.25,-0.5,1.,0.,0.75,-1.), (0.,-0.5,1.,0.,1.,-1.),
                (-0.25,-0.25,1.,0.5,0.5,-1.), (-0.25,-0.25,1.,0.251,0.251,-1.),
                (0.25,0.25,0.,0.,0.,-1.), (0.25,-0.5,1.,0.,0.,-1.),
                (1.25,-1.,0.125,0.,0.125,-1.), (0.25,-0.5,0.25,0.,1.,1.),
                (0.25,-0.25,-0.25,0.,1.,-1.), (0.25,-0.25,2.,0.,1.,-1.),
                (0.25,0.,-0.0625,0.,0.,-1.), (0.25,0.,0.,0.,1.,0.),
                (2.,0.25,1.,-0.25,0.,-1.), (0.25,0.,0.,0.,0.25,-1.),
                (0.25,-0.5,0.4375,0.,1.,-1.), (-0.25,-0.5,1.,1.,1.,-1.),
                (0.25,-0.5,1.,0.,1.,-2.), (0.25,-0.5,1.,0.,1.,-0.9375),
            ] {
                paths.push((V::new(x,y,z),V::new(dx,dy,dz)));
            }
        }
        if !paths.is_empty() {
            paths.extend([(V::new(0.25,-0.5,1.),V::new(0.,1.,-1.));2]);
        }
        words.push(paths.len() as u32);
        for (i,(p,d)) in paths.iter().copied().enumerate() {
            xyz(&mut words,p);
            xyz(&mut words,d);
            let (o,axis)=self.plane(0);
            let Some(mut state)=Crossing::new(p,d,(o,axis),0.,0.0625) else {
                words.push(0); continue;
            };
            words.push(1);
            for x in state.path.into_iter().flat_map(|v| v.0).chain(state.band) {
                wide(&mut words,x);
            }
            // A prior face has already supplied the same or a later entry.
            if i+2>=paths.len() { state.entry=if i+1==paths.len(){0.75}else{0.5}; }
            let mut visited=0u32;
            for j in 0..self.nodes[0].end as usize {
                let node=self.nodes[j];
                let area=Aabb{min:node.lo,max:node.hi};
                if !state.meets(&area,1e-5) { continue; }
                visited |= 1<<j;
                if node.triangle==END { continue; }
                let face=node.triangle as usize;
                let t=self.triangles[face].map(|idx| self.vertices[idx as usize]);
                state.visit(self,face,t,axis);
            }
            words.push(visited);
            wide(&mut words,state.entry);
            words.extend([state.concave as u32,state.covered as u32,state.arrival.is_some() as u32]);
            wide(&mut words,state.arrival.unwrap_or(0.));
            words.push(state.point().is_some() as u32);
            xyz(&mut words,state.point().unwrap_or(V::ZERO));
        }
        if label=="touch" {
            let a=V::new(1.,1.,0.);
            let b=V::new(2.,2.,0.);
            let p=V::new(2.0f32.powi(-80),0.,0.);
            let d=V::new(1.5,1.5,0.);
            for v in [a,b,V::Z,p,d] { xyz(&mut words,v); }
            wide(&mut words,edge_area(a.into(),b.into(),V::Z.into(),p.into(),d.into()));
            let h=Crossing::new(V::Z,-V::Z,(V::ZERO,V::Z),0.,0.0625).unwrap();
            for z in [0.,1.] {
                words.push(h.meets(&Aabb{min:V::Z*z,max:V::splat(1.)},0.) as u32);
            }
            let local=Geometry {kind:Kind::Empty,centre:V::ZERO,axes:[V::X,V::Y,V::Z]};
            for at in [V::ZERO,V::new(-5e-12,0.,0.),V::new(0.,-1.,0.),V::new(0.,1.,0.)] {
                let mut count=0;
                self.query_triangles(&local,Pose::IDENTITY,Aabb{min:at,max:at},|_| count+=1);
                words.push(count);
            }
        }
        print!("feature");
        for w in words { print!(" {w:08x}"); }
        println!();
    }
}
