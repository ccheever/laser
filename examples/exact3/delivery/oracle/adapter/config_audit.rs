// Inputs are already valid UTF-8. Exercise splits within multibyte
// scalars, absent options and explicitly empty IDs with the stock API.
use super::{Seed,stock};
use delivery_k::startup::del_host_config;

pub(super) fn exercise(trials:usize)->usize {
    let mut random=Seed(0x6683fa3a9d7192c1);
    let mut cfg:stock::DeliveryBootstrap=serde_json::from_str(r#"{"domain":"","channel":"","origin":"","root_version":0,"root_text":"","target":"","runtime_abi":0,"plan_format":0,"schema_version":0}"#).unwrap();
    let mut bytes=[0u8;65];
    let mut actual=vec![];
    for i in 0..trials {
        let mut word=|| {
            let mut s=String::new();
            for _ in 0..random.next()%11 {
                s.push(char::from_u32((random.next()%0x110000) as u32).unwrap_or(':'));
            }
            s
        };
        cfg.domain=word();
        cfg.channel=word();
        cfg.embedded_bundle_id=(i%2==0).then(&mut word);
        cfg.schema_version=random.next() as u32;
        cfg.min_schema_version=(i%4<2).then(||random.next() as u32);
        let schema=stock::Schema{min_read:0,max_read:0,writes:0};
        let e=cfg.into_host_config(Default::default(),Default::default(),schema,Default::default()).envelope;
        actual.clear();
        let mut state=[0;3];
        let mut part=&[][..];
        let mut op=0;
        for _ in 0..84 {
            let n=part.len().min(1+random.next()%64);
            let next=del_host_config(&mut state,cfg.schema_version,cfg.min_schema_version.unwrap_or_default(),
                cfg.min_schema_version.is_some(),cfg.embedded_bundle_id.is_some(),op,n==part.len(),&part[..n],&mut bytes).unwrap();
            actual.extend_from_slice(&bytes[..state[2] as usize]);
            part=match next {
                4=>break,
                same if same==op=>&part[n..],
                1=>cfg.embedded_bundle_id.as_ref().unwrap().as_bytes(),
                2=>cfg.domain.as_bytes(),
                3=>cfg.channel.as_bytes(),
                _=>panic!("{i} {cfg:?} {state:?}"),
            };
            op=next;
        }
        assert_eq!((state[0],state[1],actual.as_slice()),(4,e.min_schema_version,e.embedded_bundle_id.as_bytes()),"{i} {cfg:?}");
    }
    trials
}
