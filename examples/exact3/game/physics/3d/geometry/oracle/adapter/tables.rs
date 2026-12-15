use exact_game_data as gd;
#[derive(Clone, Debug, PartialEq)]
pub struct Shapes3D {
    hulls: Shared<Vec<Shared<ConvexHull3D>>>,
    meshes: Shared<Vec<Shared<TriMesh3D>>>,
    store: Shared<Vec<u32>>,
}
impl Shapes3D {
    pub fn seal(hulls:Vec<ConvexHull3D>,meshes:Vec<TriMesh3D>)->Result<Self,StepError>{
        let mut items=Vec::new();
        for h in &hulls{items.extend_from_slice(&h.store);}
        for m in &meshes{items.extend_from_slice(&m.store);}
        let mut store=vec![0;items.len()+3];
        let status=kg::p3_shapes_seal(&items,hulls.len().try_into().unwrap(),meshes.len().try_into().unwrap(),&mut store).unwrap();
        assert_eq!(status,0);
        Ok(Self::project_table(store))
    }
    fn project_table(mut store:Vec<u32>)->Self{
        store.truncate(store[2] as usize);
        let mut items=&store[3..];
        let hulls=(0..store[0]).map(|_|{
            let n=kg::p3_hull_words(items[0],items[1],items[2]).unwrap();
            Shared::new(ConvexHull3D::project(items.split_off(..n as usize).unwrap().to_vec()))
        }).collect();
        let meshes=(0..store[1]).map(|_|{
            let n=kg::p3_mesh_words(items[0],items[1]).unwrap();
            Shared::new(TriMesh3D::project(items.split_off(..n as usize).unwrap().to_vec()))
        }).collect();
        Self{hulls:Shared::new(hulls),meshes:Shared::new(meshes),store:Shared::new(store)}
    }
}
impl gd::Named for Shapes3D {const NAME:&'static str="exact.physics.shapes_3d";}
impl gd::SavedField for Shapes3D {const INLINE:bool=false;}
type HullList=Shared<Vec<Shared<ConvexHull3D>>>;
type MeshList=Shared<Vec<Shared<TriMesh3D>>>;
const TABLE_ID:u64=gd::fnv1a(<Shapes3D as gd::Named>::NAME.as_bytes());
static TABLE_FIELDS:&[gd::Slot]=&[
    gd::Slot{tag:0,name:"hulls",shape:HullList::shape,skip:HullList::skip,default:None},
    gd::Slot{tag:1,name:"meshes",shape:MeshList::shape,skip:MeshList::skip,default:None},
];
impl Data for Shapes3D {
    fn about()->gd::About{
        gd::About::Record("Shapes3D",gd::Fields{
            form:gd::Form::Named,marked:&gd::DESCRIBED,fields:&[
                gd::Told{unit:"",default:None,about:HullList::about},
                gd::Told{unit:"",default:None,about:MeshList::about},
            ]})
    }
    fn shape()->gd::Shape{
        let mut bytes=[0;512];
        let len=kg::p3_shapes_schema(&mut bytes).unwrap();
        let mut shape=gd::Shape::decode(&mut gd::Reader::new(&bytes[..len as usize])).unwrap();
        let gd::Shape::Record(root)=&mut shape else{unreachable!()};
        root.name=gd::shown(<Self as gd::Named>::NAME);
        for (slot,field) in TABLE_FIELDS.iter().zip(&mut root.fields){
            field.name=slot.name;
            let gd::Shape::Seq(item,_)=&mut field.shape else{unreachable!()};
            let gd::Shape::Record(record)=item.as_mut() else{unreachable!()};
            let mesh=slot.tag==1;
            record.name=if mesh{"exact.physics.tri_mesh_3d"}else{"exact.physics.convex_hull_3d"};
            record.fields[0].name="vertices";
            record.fields[1].name=if mesh{"triangles"}else{"faces"};
            let gd::Shape::Seq(v,_)=&mut record.fields[0].shape else{unreachable!()};
            let gd::Shape::Record(vector)=v.as_mut() else{unreachable!()};
            vector.name="Vec3";
            for (f,name) in vector.fields.iter_mut().zip(["x","y","z"]){f.name=name;}
        }
        shape
    }
    fn encode(&self,w:&mut gd::Writer){
        let mut bytes=vec![0;self.store.len()*4];
        let len=kg::p3_shapes_encode(&self.store,&mut bytes,0).unwrap();
        w.raw(&bytes[..len as usize]);
    }
    fn decode(r:&mut gd::Reader)->Result<Self,gd::DecodeError>{
        // Cross-version field navigation belongs to game/data's Reader.
        if r.saved_fields(TABLE_ID).is_some(){
            let mut cursor=gd::Cursor::default();
            cursor.plan(r,TABLE_ID,TABLE_FIELDS)?;
            let hulls=cursor.field::<Vec<ConvexHull3D>>(r)?;
            let meshes=cursor.field::<Vec<TriMesh3D>>(r)?;
            cursor.finish(r);
            return Ok(Self::seal(hulls,meshes).unwrap());
        }
        let base=r.position();
        let mut size=64;
        loop{
            let mut store=vec![0;size*4];
            let result=kg::p3_shapes_decode(r.rest(),0,&mut vec![0;size],&mut store,&mut vec![0;size*4]).unwrap();
            if result.code==8{size*=2;continue;}
            r.take(result.pos as usize)?;
            let at=base+result.at as usize;
            return match (result.code,result.why){
                (0,_)=>Ok(Self::project_table(store)),
                (1,_)=>Err(gd::DecodeError::End{at}),
                (2,3)=>Err(gd::DecodeError::Invalid{at,what:"a count within the bytes"}),
                (2,0x5033)=>Err(gd::DecodeError::Invalid{at,what:"invalid sealed topology"}),
                status=>panic!("table reader {status:?}"),
            }
        }
    }
    fn skip(r:&mut gd::Reader)->Result<(),gd::DecodeError>{
        if r.saved_fields(TABLE_ID).is_some(){return gd::step(r,TABLE_ID,TABLE_FIELDS)}
        Self::decode(r).map(drop)
    }
}
