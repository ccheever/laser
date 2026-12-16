use super::*;
use records::{Collection, Descriptor, Holding, Projection, Scalar, Source};

pub fn shape_id(plan: &CollectionPlan) -> Result<u32, String> {
    Ok(k::eo_shape_id(&wire::schema(plan)?).expect("admitted schema"))
}

pub fn descriptor(plan: &CollectionPlan, app: &str) -> Result<Descriptor<'static>, String> {
    freeze(Parts::build(plan, app, None)?)
}

pub fn catalog(plan: &CollectionPlan, app: &str, shape: u32) -> Result<Descriptor<'static>, String> {
    freeze(Parts::build(plan, app, Some(shape))?)
}

fn freeze(parts:Parts)->Result<Descriptor<'static>,String>{
    let shape=parts.shape;
    let sources = parts.source.into_iter().map(|id| Source {
        id,
        collections: Box::leak(Box::new([parts.id])),
    }).collect::<Vec<_>>();
    let parts = Box::leak(Box::new(parts));
    Ok(Descriptor {
        sources: sources.leak(),
        collections: Box::leak(Box::new([parts.borrow(shape)])),
    })
}

pub(crate) struct Parts {
    shape: u32,
    pub(crate) id: u32,
    version: u32,
    fields: Vec<records::Field>,
    primary: Vec<u32>,
    order: Vec<Projection>,
    source: Option<u32>,
    prefix_len: usize,
    pub(crate) served_position: Option<u32>,
}

impl Parts {
    pub(crate) fn new(plan: &CollectionPlan, app: &str) -> Result<Self, String> {
        Self::build(plan, app, Some(0))
    }

    fn build(plan: &CollectionPlan, app: &str, shape: Option<u32>) -> Result<Self, String> {
        let schema = wire::schema(plan)?;
        if !k::eo_part_fits(app.len() as u64).unwrap() {
            return Err(format!("collection {:?}: {:?}",plan.declaration().name,records::Invalid::Length));
        }
        let mut dst = vec![0; k::eo_layout(&schema).unwrap() as usize];
        let n = match shape {
            Some(id)=>k::eo_catalog(&schema,app.as_bytes(),id,&mut dst),
            None=>k::eo_descriptor(&schema,app.as_bytes(),&mut dst)
        }.unwrap() as usize;
        let position=k::eo_position(&schema).unwrap();
        assert_ne!(n, 0);
        assert_eq!(n,14+3*dst[3] as usize,"catalog field count");
        assert_eq!(dst[13], Holding::Windowed as u32,"catalog holding");
        let fields = dst[14..n].chunks_exact(3).map(|row| records::Field {
            number: row[0],
            scalar: [Scalar::Unsigned, Scalar::Signed, Scalar::Number, Scalar::Boolean, Scalar::Text][row[1] as usize],
            nullable: row[2] != 0,
            apart: None,
        }).collect();
        Ok(Self {
            shape:dst[1],
            id: dst[0],
            version: dst[2],
            fields,
            primary: dst[5..5+dst[4] as usize].to_vec(),
            order: [(dst[8],dst[9]),(dst[10],0)].into_iter().take(dst[7] as usize)
                .map(|(field,desc)| Projection { field, descending:desc!=0 }).collect(),
            source: (dst[11]!=0).then_some(dst[11]),
            prefix_len: dst[12] as usize,
            served_position: std::num::NonZeroU32::new(position).map(|v|v.get()),
        })
    }

    fn borrow(&self, shape: u32) -> Collection<'_> {
        Collection {
            id: self.id,
            holding: Holding::Windowed,
            shape,
            version: self.version,
            fields: &self.fields,
            primary: &self.primary,
            order: &self.order,
            prefix_len: self.prefix_len,
        }
    }

    pub(crate) fn with_collection<T>(&self, shape:u32, f:impl FnOnce(Collection<'_>) -> T) -> T {
        f(self.borrow(shape))
    }
}
