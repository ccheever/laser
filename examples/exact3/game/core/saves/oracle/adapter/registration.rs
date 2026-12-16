#[derive(Clone)]
pub(crate) struct Migrations {
    current: Identity,
    registry: crate::ks::GcMigrations,
    pairs: Vec<u64>,
    ranges: Vec<crate::ks::GcMigrationPath>,
    operations: Vec<Migration>,
    invalid_chain: Option<(Identity, Identity)>,
}

fn identity_row(id:Identity)->crate::ks::GcIdentity {
    crate::ks::GcIdentity {logic:id.logic,content:id.content}
}
fn as_identity(id:crate::ks::GcIdentity)->Identity {
    Identity {logic:id.logic,content:id.content}
}
impl Migrations {
    fn new(current:Identity)->Self {
        Self {
            current,
            registry:crate::ks::GcMigrations {
                hook:crate::ks::GcLoadHook{installed:true,logic:current.logic,content:current.content,..Default::default()},
                ..Default::default()
            },
            pairs:vec![], ranges:vec![], operations:vec![], invalid_chain:None
        }
    }
    fn append(&mut self,old:Identity,target:Identity,steps:Vec<Migration>) {
        self.ranges.push(Default::default());
        self.pairs.extend([0,0]);
        self.registry=crate::ks::gc_saves_register(&self.registry,&mut self.pairs,&mut self.ranges,
            identity_row(old),identity_row(target),super::save_count(steps.len())).unwrap();
        assert_eq!(self.registry.count as usize,self.ranges.len());
        self.operations.extend(steps);
    }
    fn steps(&self,index:usize)->&[Migration] {
        let span=self.ranges[index];
        &self.operations[span.first as usize..][..span.count as usize]
    }
    fn listed(&self)->Vec<crate::ks::GcIdentity> {
        let mut rows=vec![Default::default();self.ranges.len()];
        let n=crate::ks::gc_saves_listed(&self.registry,&self.pairs,&mut rows).unwrap();
        assert_eq!(n as usize,rows.len());
        rows
    }
}
fn decision(m:Option<&Migrations>,old:Identity,now:Identity)->crate::ks::GcIdentityDecision {
    crate::ks::gc_saves_decide(&m.map(|r|r.registry).unwrap_or_default(),
        m.map_or(&[][..],|r|r.pairs.as_slice()),identity_row(old),identity_row(now)).unwrap()
}
