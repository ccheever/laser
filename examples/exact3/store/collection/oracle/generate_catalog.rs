use crate::{
    k,
    origin_fixture::{APP, COLLECTION, NAME, PROJECTED},
    Stream,
};
use exact_collection_api::{origin::*, Collection, Holding, Invalid, Scalar, Wire};
pub(super) struct Origin<'a> {
    collection: &'a Collection<'a>,
    names: (&'a str, &'a str),
}
include!("catalog.inc");
pub fn generate(r: &mut Stream, i: usize) {
    let origin = Origin {
        collection: &COLLECTION,
        names: (APP, NAME),
    };
    let expected = catalog(&origin).unwrap();
    let mut installed = if r.pick(6) == 0 {
        expected.clone()
    } else {
        let other = r.word();
        let label = r.word();
        let names = (
            if r.pick(3) == 0 { APP } else { &other },
            if r.pick(4) == 0 { NAME } else { &label },
        );
        let base = if r.pick(2) == 0 {
            COLLECTION
        } else {
            PROJECTED
        };
        let c = Collection {
            id: collection_id(names.0, names.1).unwrap_or_default(),
            version: r.next() as u32,
            ..base
        };
        catalog(&Origin {
            collection: &c,
            names,
        })
        .unwrap()
    };
    r.alter(&mut installed, i);
    if !installed.is_empty() && r.pick(15) == 0 {
        installed[0] = i as u8
    }
    let mut h = [0; 512];
    let spec = crate::positions::catalog(&[COLLECTION], &[]);
    assert_eq!(
        k::col_origin_select(
            &spec,
            APP.as_bytes(),
            NAME.as_bytes(),
            false,
            &mut h,
            &mut [0; 21]
        ),
        Ok(0)
    );
    let actual = k::col_recover(
        &mut h,
        &expected,
        &installed,
        &[0; 8],
        true,
        true,
        0,
        3,
        0,
        &mut [0; 3],
    );
    let code = match check_catalog(&origin, &installed) {
        Ok(()) => 5,
        Err(OriginRefusal::IdCollision) => 302,
        Err(OriginRefusal::Descriptor) => 304,
        Err(OriginRefusal::Damaged) => 308,
        Err(OriginRefusal::OtherApp { app, name }) => {
            for (index, bytes) in [(11, app.as_bytes()), (12, name.as_bytes())] {
                let p = h[index] as usize;
                assert_eq!(h[p] as usize, bytes.len(), "catalog {installed:?}");
                for (j, b) in bytes.iter().enumerate() {
                    assert_eq!(
                        (h[p + 1 + j / 8] >> (8 * (j % 8))) as u8,
                        *b,
                        "catalog {installed:?}"
                    )
                }
            }
            306
        }
        e => panic!("catalog {installed:?} {e:?}"),
    };
    assert_eq!(actual, Ok(code), "catalog {installed:?}");
}
