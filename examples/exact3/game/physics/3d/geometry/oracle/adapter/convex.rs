// Installed only in the temporary copy of physics-core. Translate the K
// constructor's packed output into the private fields used by Rust queries.
    fn from_words(kind:u32,vertices:Vec<Point>,radius:f64,edges:u32,topology:&[u32],solid:bool)->Self {
        let bits=vertices.iter().flat_map(|p|p.0.map(f64::to_bits)).collect::<Vec<_>>();
        let size=group_bridge::pc_hull_size(kind,vertices.len().try_into().unwrap(),topology.len().try_into().unwrap()).unwrap();
        let mut raw=vec![0;u32::try_from(size).unwrap() as usize];
        let used=group_bridge::pc_convex(kind,&bits,radius,edges,topology,solid,&mut raw).unwrap();
        assert_ne!(used,0);
        raw.truncate(used as usize);
        Self::from_geometry_words(raw)
    }
    pub fn from_geometry_words(raw:Vec<u64>)->Self {
        let n=raw[2] as usize;
        let m=raw[3] as usize;
        let mut at=5+3*n;
        let vertices=raw[5..at].chunks_exact(3).map(|p|Point([p[0],p[1],p[2]].map(f64::from_bits))).collect();
        let edges=raw[at..at+2*m].chunks_exact(2).map(|e|[e[0] as usize,e[1] as usize]).collect();
        at+=2*m;
        let mut faces=Vec::new();
        for _ in 0..raw[4] {
            let count=raw[at] as usize;
            let outward=Point([raw[at+1],raw[at+2],raw[at+3]].map(f64::from_bits));
            at+=4;
            let indices=raw[at..at+count].iter().map(|&v|v as usize).collect();
            faces.push(Face{indices,outward});
            at+=count;
        }
        assert_eq!(at,raw.len());
        Self{vertices,edges,faces,solid:raw[1]!=0,radius:f64::from_bits(raw[0])}
    }
    pub fn rounded(vertices:Vec<Point>,radius:f64)->Self {
        Self::from_words(0,vertices,radius,0,&[],false)
    }
    pub fn spatial(vertices:Vec<Point>,faces:impl IntoIterator<Item=Vec<usize>>,edges:Vec<[usize;2]>,solid:bool)->Self {
        let count=edges.len().try_into().unwrap();
        let mut topology=edges.into_iter().flatten().map(|v|u32::try_from(v).unwrap()).collect::<Vec<_>>();
        for face in faces {
            topology.push(face.len().try_into().unwrap());
            topology.extend(face.into_iter().map(|v|u32::try_from(v).unwrap()));
        }
        Self::from_words(2,vertices,0.,count,&topology,solid)
    }
