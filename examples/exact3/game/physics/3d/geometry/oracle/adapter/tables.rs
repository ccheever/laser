use exact_game_data as gd;
use std::cell::RefCell;

// The Rust World clones just this opaque session reference. K owns the
// immutable words, hull and mesh directory, and validated mesh views.
#[derive(Clone)]
pub struct Shapes3D(Shared<RefCell<kg::bank::host::Session>>);
impl std::fmt::Debug for Shapes3D {
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {
        f.debug_struct("Shapes3D").field("hulls",&self.count(1)).field("meshes",&self.count(2)).finish()
    }
}
impl PartialEq for Shapes3D {
    fn eq(&self,other:&Self)->bool {
        let words=other.words(0,0);
        self.0.borrow_mut().matches(0,&words).unwrap()
    }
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
    fn project_table(store:Vec<u32>)->Self{
        let mut bank=kg::bank::host::Session::new(1).unwrap();
        bank.create(0).unwrap();
        assert!(bank.load(0,&store).unwrap());
        Self(Shared::new(RefCell::new(bank)))
    }
    fn count(&self,kind:u32)->u32{
        self.0.borrow_mut().count(0,kind).unwrap()
    }
    fn words(&self,kind:u32,ordinal:u32)->Vec<u32>{
        let mut bank=self.0.borrow_mut();
        let n=bank.read(0,kind,ordinal.into(),&mut []).unwrap();
        assert_ne!(n,0);
        let mut words=vec![0;n as usize];
        assert_eq!(bank.read(0,kind,ordinal.into(),&mut words).unwrap(),n);
        words
    }
    fn hull(&self,i:u32)->Shared<ConvexHull3D>{
        Shared::new(ConvexHull3D::project(self.words(1,i)))
    }
    fn mesh(&self,i:u32)->Shared<TriMesh3D>{
        Shared::new(TriMesh3D::project(self.words(2,i)))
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
        let words=self.words(0,0);
        let n=kg::bank::p3_bank_scale(words.len().try_into().unwrap(),4).unwrap();
        let mut bytes=vec![0;n as usize];
        let len=kg::p3_shapes_encode(&words,&mut bytes,0).unwrap();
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
        let mut size=64u32;
        loop{
            let capacity=kg::bank::p3_bank_scale(size,4).unwrap() as usize;
            let mut store=vec![0;capacity];
            let result=kg::p3_shapes_decode(r.rest(),0,&mut vec![0;size as usize],&mut store,&mut vec![0;capacity]).unwrap();
            if result.code==8{
                let next=kg::bank::p3_bank_grow(size,64).unwrap();
                assert!(next>size,"sealed table exceeds one ABI slice");
                size=next;
                continue;
            }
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
