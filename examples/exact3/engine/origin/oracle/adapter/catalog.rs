use super::*;
use records::{Collection, Descriptor, Holding, Projection, Scalar, Source};

pub fn shape_id(plan: &CollectionPlan) -> Result<u32, String> {
    Ok(k::eo_shape_id(&wire::schema(plan)?).expect("admitted schema"))
}

pub fn descriptor(plan: &CollectionPlan, app: &str) -> Result<Descriptor<'static>, String> {
    catalog(plan, app, shape_id(plan)?)
}

pub fn catalog(plan: &CollectionPlan, app: &str, shape: u32) -> Result<Descriptor<'static>, String> {
    let parts = Parts::build(plan, app, shape)?;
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
    id: u32,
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
        Self::build(plan, app, 0)
    }

    fn build(plan: &CollectionPlan, app: &str, shape: u32) -> Result<Self, String> {
        let schema = wire::schema(plan)?;
        let mut dst = vec![0; 14 + (plan.declaration().entities.len() + 1) * 3];
        let n = k::eo_catalog(&schema, app.as_bytes(), shape, &mut dst).unwrap() as usize;
        assert_ne!(n, 0);
        assert_eq!(dst[13], Holding::Windowed as u32);
        let fields = dst[14..n].chunks_exact(3).map(|row| records::Field {
            number: row[0],
            scalar: [Scalar::Unsigned, Scalar::Signed, Scalar::Number, Scalar::Boolean, Scalar::Text][row[1] as usize],
            nullable: row[2] != 0,
            apart: None,
        }).collect();
        Ok(Self {
            id: dst[0],
            version: dst[2],
            fields,
            primary: dst[5..5+dst[4] as usize].to_vec(),
            order: [(dst[8],dst[9]),(dst[10],0)].into_iter().take(dst[7] as usize)
                .map(|(field,desc)| Projection { field, descending:desc!=0 }).collect(),
            source: (dst[11]!=0).then_some(dst[11]),
            prefix_len: dst[12] as usize,
            served_position: (dst[3] as usize > plan.declaration().entities.len()).then_some(dst[3]),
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
