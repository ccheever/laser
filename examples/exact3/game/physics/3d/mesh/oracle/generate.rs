// Reproducible mixed valid and invalid topology streams for the native decoder.
use exact_game_data::{Data, DecodeError, Reader, Writer};
use exact_game_physics_3d::TriMesh3D;
use mesh_bridge as k;

struct Random(u64);
impl Random {
    fn word(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 32) as u32
    }
}

fn main() {
    let mut rng = Random(0x39d1_57a1);
    let mut bytes = Vec::new();
    let mut output = [0u8; 2048];
    let mut packed = [0u32; 512];
    let mut store = vec![0u32; 8192];
    let mut work = [0u32; 1024];
    let mut counts = [0usize; 4];
    let mut w = Writer::new();
    let limit: usize = std::env::args().nth(1).map_or(1_000_000, |n| n.parse().unwrap());
    let special = [0u32, 0x80000000, 0x7f800000, 0xff800000, 0x7fc00123, 1, 0x80000001];
    for case in 0..limit+9*special.len() {
        bytes.clear();
        let at = (rng.word() & 7) as usize;
        bytes.resize(at, 0xcd);
        let n = 3 + rng.word() % 12;
        let faces = 1 + rng.word() % (n - 2);
        bytes.extend(n.to_le_bytes());
        for i in 0..n {
            let v = [(i % 2) as f32, (i / 2) as f32, (rng.word() as i32 as f32) * 1e-10];
            for x in v { bytes.extend(x.to_le_bytes()); }
        }
        let split = bytes.len();
        bytes.extend(faces.to_le_bytes());
        for j in 0..faces {
            let mut ids = [j, j+1, j+2];
            if j%2 != 0 { ids.swap(0,1); }
            for id in ids { bytes.extend(id.to_le_bytes()); }
        }
        let p = at + (rng.word() as usize % (bytes.len()-at));
        let b = if rng.word() & 1 == 0 {at} else {split};
        let coord = at+4+4*(rng.word()%(3*n)) as usize;
        let face = split+4+4*(rng.word()%(3*faces)) as usize;
        // Every component of the first face takes each exceptional bit pattern.
        if case >= limit {
            let case = case-limit;
            let pos = at + 4 + 4*(case % 9);
            bytes[pos..pos+4].copy_from_slice(&special[case/9].to_le_bytes());
        } else { match case % 16 {
            0 => bytes.truncate(p),
            1 => bytes[b..b+4].copy_from_slice(&u32::MAX.to_le_bytes()),
            2 => bytes[b..b+4].fill(0),
            3 => bytes[p] = (case / 16) as u8,
            4 => bytes[coord..coord+4].copy_from_slice(&rng.word().to_le_bytes()),
            5 => bytes[coord..coord+4].copy_from_slice(&f32::NAN.to_le_bytes()),
            6 => bytes[face..face+4].copy_from_slice(&n.to_le_bytes()),
            7 => bytes[face..face+4].copy_from_slice(&(rng.word()%n).to_le_bytes()),
            8 => bytes.extend(rng.word().to_le_bytes()),
            9 => bytes[b..b+4].copy_from_slice(&(rng.word()%40).to_le_bytes()),
            10 => bytes[split+4..].fill(0),
            11 => bytes[at+4..split].fill(0),
            12 => bytes[coord..coord+4].copy_from_slice(&(-0.0f32).to_le_bytes()),
            13 => bytes.truncate(split+(rng.word()%4) as usize),
            14 => { for byte in &mut bytes[at..] { *byte = rng.word() as u8; } }
            _ => {}
        }
        }
        let mut r=Reader::new(&bytes);
        r.take(at).unwrap();
        let answer=TriMesh3D::decode(&mut r);
        #[cfg(transport)]
        compare_stream(&bytes,at,&answer,r.position(),case);
        let got=k::p3_mesh_decode(&bytes, at as u32, &mut packed, &mut store, &mut work)
            .unwrap_or_else(|e| panic!("case {case}: {bytes:02x?} {e:?}"));
        let (code, where_at, why, bucket) = match answer {
            Ok(value) => {
                assert_eq!(got.code,0,"case {case}: {bytes:02x?}");
                w.clear();
                value.encode(&mut w);
                let end=k::p3_mesh_encode(&store,&mut output[..r.position()],at as u32).unwrap() as usize;
                assert_eq!(end,r.position(),"case {case}: {bytes:02x?}");
                assert_eq!(&output[at..end],w.as_bytes(),"case {case}: {bytes:02x?}");
                let mut ids=vec![u32::MAX;store[1] as usize];
                assert_eq!(k::p3_mesh_clusters(&store,&mut ids).unwrap(),0);
                assert_eq!(ids,value.triangle_clusters(),"case {case}: {bytes:02x?}");
                (0,0,0,0)
            }
            Err(DecodeError::End{at}) => (1,at,0,1),
            Err(DecodeError::Invalid{at,what:"a count within the bytes"}) => (2,at,3,2),
            Err(DecodeError::Invalid{at,what:"invalid sealed topology"}) => (2,at,0x5033,3),
            Err(e) => panic!("case {case}: {bytes:02x?} {e:?}"),
        };
        assert_eq!((got.code,got.at as usize,got.why,got.pos as usize),
                   (code,where_at,why,r.position()), "case {case}: {bytes:02x?}");
        counts[bucket]+=1;
    }
    #[cfg(transport)]
    fragments();
    println!("{counts:?}");
}


#[cfg(transport)]
fn compare_stream(bytes: &[u8], at: usize, answer: &Result<TriMesh3D, DecodeError>, pos: usize, case: usize) {
    let mut input = Reader::new(bytes);
    input.take(at).unwrap();
    let actual = projected::TriMesh3D::decode(&mut input);
    assert_eq!(pos,input.position(),"case {case}: {bytes:02x?}");
    match (answer,actual) {
        (Ok(value),Ok(other)) => {
            let mut a=Writer::new();
            let mut b=Writer::new();
            value.encode(&mut a);
            other.encode(&mut b);
            assert_eq!(a.as_bytes(),b.as_bytes(),"case {case}: {bytes:02x?}");
            assert_eq!(value.triangle_clusters(),other.triangle_clusters());
            let bits = |vertices: &[exact_game_math::Vec3]| vertices.iter()
                .map(|p| [p.x,p.y,p.z].map(f32::to_bits)).collect::<Vec<_>>();
            assert_eq!(bits(value.topology().0),bits(other.topology().0),"case {case}: {bytes:02x?}");
            assert_eq!(value.topology().1,other.topology().1);
        }
        (Err(a), Err(b)) => assert_eq!(a,&b,"case {case}: {bytes:02x?}"),
        (a,b) => panic!("case {case}: {bytes:02x?} {a:?} {b:?}"),
    }
}

#[cfg(transport)]
fn fragments() {
    use exact_game_math::Vec3 as V;
    let mut cases = 0;
    for n in [338,339,340,341,342,681,682,683] {
        let mut vertices = vec![V::ZERO;n];
        vertices[1] = V::X;
        vertices[2] = V::Z;
        let mesh=TriMesh3D::seal(vertices,vec![[0,1,2]]).unwrap();
        let mut saved=Writer::new();
        mesh.encode(&mut saved);
        let mut bytes=vec![0xcd;3];
        bytes.extend(saved.as_bytes());
        let len=bytes.len();
        bytes.extend([0;7]);
        for end in (len-20..=len+7).chain(4096..=4103) {
            if end>bytes.len() {continue;}
            let mut input=Reader::new(&bytes[..end]);
            input.take(3).unwrap();
            let answer=TriMesh3D::decode(&mut input);
            compare_stream(&bytes[..end],3,&answer,input.position(),cases);
            cases+=1;
        }
    }
    assert_eq!(cases, 275);
}
