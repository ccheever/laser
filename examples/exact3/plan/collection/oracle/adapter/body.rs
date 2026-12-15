use super::{named, Declaration, Error, Refusal};
use crate::{table_id, PlanError};
use plan_collection_k::ffi;

fn optional(id:Option<u32>) -> u64 {
    id.map_or(0, |i| (1<<32) | u64::from(i))
}

pub(super) fn check<const EXTENDED:bool, const PROJECTED:bool>(
    data:&[u8], d:&Declaration, expected:u8
) -> Result<usize,Error> {
    let second_key=d.served.as_ref().and_then(|part|part.second_key);
    let meta=[d.shape.0 as u64,d.key.0 as u64,d.authority as u64,d.region.0 as u64,
              d.pending.0 as u64,d.current.0 as u64,d.failure.0 as u64,
              d.served.is_some() as u64,optional(second_key.map(|i|i.0))];
    let entities:Vec<_>=d.entities.iter().map(|name|name.len() as u32).collect();
    #[cfg(feature="account-work")]
    let sites=d.sites.k_loan();
    #[cfg(not(feature="account-work"))]
    let sites=&d.sites;
    let mut rows=Vec::with_capacity(7*sites.len());
    for w in sites {
        rows.extend([w.action.0 as u64,w.statement_offset as u64,w.operation as u64,
                     w.argument.offset as u64,w.argument.len as u64,
                     optional(w.result.map(|id|id.0)),optional(w.pending.map(|id|id.0))]);
    }
    let mut result=[0;9];
    let mut scratch=vec![0;12+8*sites.len()];
    let ok=ffi::plan_guard_check(data,&d.order,&meta,&entities,&rows,EXTENDED,PROJECTED,
                                 expected,&mut scratch,&mut result).unwrap();
    assert!(ok,"collection guard unavailable");
    eprintln!("K collection guard returned");
    let [reason,at,visits,tag,x,y,table,row,field]=result;
    #[cfg(feature="account-work")]
    d.sites.k_charge(visits as usize);
    #[cfg(not(feature="account-work"))]
    let _=visits;
    if tag!=0 {
        use PlanError::*;
        let err=match tag {
            1=>Truncated{needed:x as usize,available:y as usize},
            2=>BadMagic,
            6=>UnsupportedVersion(x as u32),
            7=>FormatDigestMismatch{expected:x,actual:y},
            8=>UnadmittedTable{id:x as u8,table:table_id::name(x as u8)},
            9=>TableDigestMismatch{table:table_id::name(table as u8),expected:x,actual:y},
            10=>BadCount(x as u32),
            14=>match (table as u32,field) {
                (u32::MAX,9)=>BadReference{table:"header",row:row as u32,field:"pool_mask"},
                (4294967294,0)=>BadReference{table:"directory",row:row as u32,field:"table_id"},
                _=>panic!("unknown guard label {result:?}"),
            },
            _=>panic!("unknown guard error {result:?}"),
        };
        return Err(Error::Format(err));
    }
    use Refusal::*;
    let refusal=match reason {
        0=>return Ok(at as usize),
        4=>Order,6=>Shape,7=>Key,8=>Region,9=>Action,10=>Statement,11=>Argument,
        12=>ResultSlot,13=>StatusSlot,14=>BodyGuard,
        _=>panic!("unknown refusal {result:?}"),
    };
    Err(named(&d.name,refusal))
}
