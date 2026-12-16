// Compare the same client and generated record layouts with in-process
// optimized Rust transitions. No VM code is replaced in this benchmark.
mod matched {
    use crate::k::{IbexAppCarrier, IbxLocalResume, LocalCall, LocalRequest};
    pub fn ibx_shared_carrier(worker: u64, handle: u64) -> Result<IbexAppCarrier, ()> {
        Ok(IbexAppCarrier {
            worker,
            handle,
            serial: 0,
        })
    }
    pub fn ibx_shared_start(
        c: &mut IbexAppCarrier,
        j: &mut LocalCall,
        ticket: u64,
        capability: u64,
    ) -> Result<bool, ()> {
        if j.phase != 0 || c.worker == 0 || c.handle == 0 || capability == 0 || c.serial == u64::MAX
        {
            return Ok(false);
        }
        c.serial += 1;
        *j = LocalCall {
            worker: c.worker,
            carrier: c.handle,
            call: c.serial,
            ticket,
            capability,
            phase: 1,
            live: 0,
            sent: 0,
        };
        Ok(true)
    }
    pub fn ibx_shared_request(
        j: &mut LocalCall,
        r: &mut [LocalRequest],
        id: u64,
        package: u64,
        operation: u64,
        args: u64,
    ) -> Result<bool, ()> {
        let n = j.live as usize;
        if j.phase != 1
            || n >= r.len()
            || package == 0
            || operation == 0
            || args == 0
            || r[..n].iter().any(|s| s.id == id)
        {
            return Ok(false);
        }
        r[n] = LocalRequest {
            call: j.call,
            id,
            package,
            operation,
            args,
        };
        j.live += 1;
        Ok(true)
    }
    pub fn ibx_shared_dispatch(
        j: &mut LocalCall,
        r: &mut [LocalRequest],
        out: &mut LocalRequest,
    ) -> Result<bool, ()> {
        if j.phase != 1 || j.sent >= j.live || j.live as usize > r.len() {
            return Ok(false);
        }
        let row = &mut r[j.sent as usize];
        if row.call != j.call || row.package == 0 {
            return Ok(false);
        }
        *out = *row;
        row.package = 0;
        row.operation = 0;
        row.args = 0;
        j.sent += 1;
        Ok(true)
    }
    pub fn ibx_shared_park(j: &mut LocalCall) -> Result<bool, ()> {
        if j.phase != 1 || j.live == 0 || j.live != j.sent {
            return Ok(false);
        }
        j.phase = 2;
        Ok(true)
    }
    pub fn ibx_shared_detach(
        c: &IbexAppCarrier,
        j: &mut LocalCall,
        ticket: u64,
        cap: u64,
        call: u64,
    ) -> Result<bool, ()> {
        if j.phase != 2
            || j.worker != c.worker
            || j.carrier != c.handle
            || j.ticket != ticket
            || j.capability != cap
            || j.call != call
        {
            return Ok(false);
        }
        j.phase = 3;
        Ok(true)
    }
    pub fn ibx_shared_find(j: &LocalCall, r: &[LocalRequest], id: u64) -> Result<u32, ()> {
        Ok(r.get(..j.live as usize)
            .and_then(|rows| rows.iter().position(|s| s.call == j.call && s.id == id))
            .unwrap_or(r.len()) as u32)
    }
    pub fn ibx_shared_resume(
        j: &mut LocalCall,
        r: &mut [LocalRequest],
        worker: u64,
        ticket: u64,
        call: u64,
        id: u64,
        kind: u32,
        payload: u64,
        out: &mut IbxLocalResume,
    ) -> Result<bool, ()> {
        if j.phase != 3
            || j.worker != worker
            || j.ticket != ticket
            || j.call != call
            || !matches!(kind, 2 | 3)
            || payload == 0
            || j.live as usize > r.len()
            || j.sent != j.live
        {
            return Ok(false);
        }
        let mut found = None;
        for (i, row) in r[..j.live as usize].iter().enumerate() {
            if row.call != call {
                return Ok(false);
            }
            if row.id == id {
                found = Some(i);
            }
        }
        let Some(i) = found else { return Ok(false) };
        *out = IbxLocalResume {
            call,
            id,
            kind,
            payload,
        };
        j.live -= 1;
        j.sent = j.live;
        r[i] = r[j.live as usize];
        r[j.live as usize] = Default::default();
        j.phase = 1;
        Ok(true)
    }
    pub fn ibx_shared_release(j: &mut LocalCall, r: &mut [LocalRequest]) -> Result<u64, ()> {
        if !matches!(j.phase, 1 | 3) || j.live as usize > r.len() {
            return Ok(0);
        }
        let handle = j.call;
        r[..j.live as usize].fill(Default::default());
        *j = Default::default();
        Ok(handle)
    }
}

macro_rules! path {
    ($name:ident, $api:ident) => {
        fn $name(ticket: u64, id: u64) -> crate::k::IbxLocalResume {
            use std::hint::black_box;
            let mut c = $api::ibx_shared_carrier(5, 7).unwrap();
            let mut j = crate::k::LocalCall::default();
            let mut rows = [crate::k::LocalRequest::default(); 1];
            let mut send = crate::k::LocalRequest::default();
            let mut out = crate::k::IbxLocalResume::default();
            assert!($api::ibx_shared_start(&mut c, &mut j, ticket, 9).unwrap());
            assert!($api::ibx_shared_request(&mut j, &mut rows, id, 11, 12, 13).unwrap());
            assert!($api::ibx_shared_dispatch(&mut j, &mut rows, &mut send).unwrap());
            let command = black_box(send);
            assert!($api::ibx_shared_park(black_box(&mut j)).unwrap());
            assert!(
                $api::ibx_shared_detach(&c, black_box(&mut j), ticket, 9, command.call).unwrap()
            );
            assert!(
                $api::ibx_shared_resume(
                    &mut j,
                    &mut rows,
                    5,
                    ticket,
                    command.call,
                    command.id,
                    2,
                    34,
                    &mut out
                )
                .unwrap()
            );
            assert_eq!(
                $api::ibx_shared_release(&mut j, &mut rows).unwrap(),
                command.call
            );
            out
        }
    };
}
use crate::k;
path!(rust_call, matched);
path!(native_call, k);

#[test]
fn paired_worker_cost() {
    use std::{hint::black_box, io::Write, mem::size_of, time::Instant};
    let vm = build_vm();
    let expected = stock::play(&vm);
    assert_eq!(expected, adapted::play(&vm));
    assert_eq!(expected, equivalent::play(&vm));
    for i in [0, 1, 44, u64::MAX] {
        assert_eq!(rust_call(i, i), native_call(i, i));
    }
    let mut log = std::fs::File::create(std::env::var("IBX_PAIRS").unwrap()).unwrap();
    writeln!(
        log,
        "bytes carrier={} job={} request={} resume={} stock_box={} adapted_job={}",
        size_of::<k::IbexAppCarrier>(),
        size_of::<k::LocalCall>(),
        size_of::<k::LocalRequest>(),
        size_of::<k::IbxLocalResume>(),
        size_of::<Box<LocalCall>>(),
        adapted::job_bytes()
    )
    .unwrap();
    writeln!(log, "workload,adapter_ns,equivalent_ns,stock_ns,repeat_ns").unwrap();
    for label in ["transitions", "live"] {
        for round in 0..23 {
            let mut ns = [0u128; 4];
            for slot in 0..4 {
                let arm = if round % 2 == 0 { slot } else { 3 - slot };
                let start = Instant::now();
                if label == "transitions" {
                    let f = black_box(if arm == 0 { native_call } else { rust_call }
                        as fn(u64, u64) -> k::IbxLocalResume);
                    for i in 0..16384 {
                        black_box(f(i, i + 1));
                    }
                } else {
                    let f = match arm {
                        0 => adapted::play,
                        1 => equivalent::play,
                        _ => stock::play,
                    };
                    for _ in 0..8 {
                        black_box(f(black_box(&vm)));
                    }
                }
                ns[arm] = start.elapsed().as_nanos();
            }
            if round >= 2 {
                if label == "transitions" {
                    // No independent shipping primitive for these transitions.
                    writeln!(log, "{label},{},{},,{}", ns[0], ns[1], ns[3]).unwrap();
                } else {
                    writeln!(log, "{label},{},{},{},{}", ns[0], ns[1], ns[2], ns[3]).unwrap();
                }
            }
        }
    }
}
