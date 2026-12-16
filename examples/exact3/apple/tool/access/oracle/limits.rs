// Built twice with opposite settings of overflow-checks and debug-assertions.
use std::panic::catch_unwind;
include!("status_reference.rs");
mod k { include!("abi/access.rs"); }

fn main() {
    let max = "work 18446744073709551615 0 18446744073709551615 0 0";
    let overflow = "work 18446744073709551615 1 18446744073709551615 0 1";
    let one = "work 1 0 0 0 1";
    let both = "work 1 0 2 0 3";
    let mut tested = 0;
    for phase in ["phase unrelated","phase change","phase remove"] {
        for tail in [vec![max],vec![overflow],vec![one,max],vec![max,one],vec![max,max],
                     vec![overflow,both],vec![both,overflow],vec![overflow,"work bad"],
                     vec!["work 1 2 3 4 5 bad",overflow],vec!["work 1 0 2 0 3 4",overflow]] {
            let mut rows = original_rows();
            rows.push(phase);
            rows.extend(tail);
            let mut log = vec![];
            for s in &rows {
                log.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
                log.extend(s.as_bytes());
            }
            let mut dst = [u64::MAX;3];
            let code = k::at_access_work(&log, cfg!(checked_counts), &mut dst).unwrap();
            let expected = catch_unwind(||status_law(&rows));
            let observed = catch_unwind(|| {
                if code == 7 { panic!("attempt to add with overflow"); }
                code
            });
            let (answer, words) = match expected {
                Err(e) => {
                    assert_eq!(e.downcast_ref::<&str>(),Some(&"attempt to add with overflow"));
                    assert_eq!(dst,[u64::MAX;3]);
                    assert!(observed.is_err(),"{rows:?}");
                    (7,vec![])
                },
                Ok(value) => {
                    assert!(observed.is_ok(),"{rows:?}");
                    work_code(value)
                }
            };
            assert_eq!(code,answer,"{rows:?}");
            assert_eq!(dst[..words.len()],words,"{rows:?}");
            println!("[{rows:?},{},{answer},{words:?}]",cfg!(checked_counts));
            tested+=1;
        }
    }
    assert!(tested>0);
}
