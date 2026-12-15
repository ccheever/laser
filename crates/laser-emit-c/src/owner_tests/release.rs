//! @ref LLP 0035#repeated-space-releases — budget and callback boundaries
//! must be identical for ordinary and paged storage.
use super::*;

// @ref LLP 0035#preparing-and-looking-up-a-constraint-together — only a
// genuine miss authorizes a caller to reuse the returned key for insertion.
#[test]
fn constraint_probe_distinguishes_invalid_input_without_taking_a_hold() {
    let graph = include_str!("../../../../examples/layout_graph.lsrk");
    let key = include_str!("../../../../examples/space_key.lsrk");
    // The compact reader accepts one file. Share the graph's Space definition
    // and keep the ordinary exports private to this test's owner.
    let schema = &key[key.find("record Space:").unwrap()..key.find("record Needs:").unwrap()];
    assert!(graph.contains(schema));
    let helpers = key[key.find("record Needs:").unwrap()..]
        .replace("@export_abi\npub fn ", "fn ")
        .replace("mix(", "key_mix(");
    let probe = include_str!("space_probe.lsrk.in");
    let source = graph
        .replace(
            "owner LayoutGraph:",
            &format!("const INVALID_PROBE: u64=4294967296\n{helpers}\nowner LayoutGraph:"),
        )
        .replace("\tfn lookup(hash:", &format!("{probe}\n\tfn lookup(hash:"));
    let (beam, owner) = host_owner(&source, "LayoutGraph").unwrap();
    let mut m = elaborate_source("layout_graph", &beam);
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    assert!(verify_module(&mut m).certify_ok);
    let driver = r#"
use host::Session;
unsafe extern "C" {
    fn allocated() -> i32;
    fn allocation_attempts() -> i32;
    fn refuse(n: i32);
}
fn check() {
    let mut s=Session::new(1).unwrap();
    s.create(0).unwrap();
    const MISS: u64 = u32::MAX as u64;
    let mut words=[11;9];
    let mut tag=[22];
    let mut deps=[0;7];
    let raw=[0;9];
    for (r,d,w,t,hints) in [(8,7,9,1,0),(9,6,9,1,0),(9,7,8,1,0),(9,7,9,0,0),(9,7,9,1,1u64<<32)] {
        deps[6]=hints;
        let result=s.probe(0,&raw[..r],&deps[..d],&mut words[..w],&mut tag[..t]).unwrap();
        assert!(u32::try_from(result).is_err());
        assert_eq!((words,tag),([11;9],[22]));
    }
    deps[6]=0;
    let mut a=raw;
    let mut b=raw;
    a[0]=1<<24;
    b[0]=1<<21;
    // Distinct writing modes have the same pinned Exact3 fingerprint.
    assert_eq!(s.probe(0,&a,&deps,&mut words,&mut tag),Ok(MISS));
    assert_eq!((words,tag),(a,[12341709306177113913]));
    let id=s.intern(0,tag[0],&words).unwrap();
    assert_ne!(id,u32::MAX);
    unsafe {refuse(1)};
    assert_eq!(s.probe(0,&a,&deps,&mut words,&mut tag),Ok(id.into()));
    assert_eq!(s.probe(0,&b,&deps,&mut words,&mut tag),Ok(MISS));
    assert_eq!((words,tag),(b,[12341709306177113913]));
    assert_eq!(unsafe {allocation_attempts()},0);
    unsafe {refuse(0)};
    let other=s.intern(0,tag[0],&words).unwrap();
    assert_ne!(other,u32::MAX);
    assert_ne!(other,id);
    assert_eq!(s.advance(0,true,id,1),Ok(1));
    assert_eq!(s.probe(0,&a,&deps,&mut words,&mut tag),Ok(MISS));
    assert_eq!(s.retain(0,id),Ok(false));
    assert_eq!(s.probe(0,&b,&deps,&mut words,&mut tag),Ok(other.into()));
    assert_eq!(s.advance(0,true,other,1),Ok(1));
    assert_eq!(s.count(0),Ok(0));
}
fn main() { check(); assert_eq!(unsafe {allocated()},0); }
"#;
    let regular = emit_owner(&m, &owner, EmitOptions::default()).unwrap();
    run_binding(regular, "space-probe", driver);
    let paged = emit_paged_owner(&m, &owner, EmitOptions::default()).unwrap();
    run_binding(paged, "paged-space-probe", driver);
}

#[test]
fn repeated_releases_stop_at_the_marker_and_preserve_the_final_hold() {
    let k = include_str!("../../../../examples/layout_graph.lsrk");
    let (beam, owner) = host_owner(k, "LayoutGraph").unwrap();
    let mut m = elaborate_source("layout_graph", &beam);
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    assert!(verify_module(&mut m).certify_ok);
    let driver = r#"
use host::Session;
unsafe extern "C" {
    fn allocated() -> i32;
    fn refuse(n: i32);
    fn allocation_attempts() -> i32;
}

fn progress(n: u32) -> u64 {
    if n==1 { 1 } else { (7u64<<32)|u64::from(n) }
}

fn trial(n: u32, limit: u32) {
    let mut s=Session::new(1).unwrap();
    s.create(0).unwrap();
    let a=[0;9];
    let mut b=a;
    b[8]=1;
    assert_eq!(s.intern(0,0,&a),Ok(0));
    assert_eq!(s.intern(0,0,&b),Ok(1));
    for _ in 0..n {
        assert_eq!(s.retain(0,0),Ok(true));
        assert_eq!(s.append(0,1,0),Ok(true));
    }
    assert_eq!(s.append(0,4,17),Ok(true));
    assert_eq!(s.append(0,1,1),Ok(true));
    assert_eq!(s.append(0,1,0),Ok(true));
    // One stale job after the last release must stay visible.
    assert_eq!(s.append(0,1,0),Ok(true));
    unsafe { refuse(1) };
    assert_eq!(s.advance(0,false,0,0),Ok(0));
    assert_eq!(s.advance(0,false,0,257),Ok(2));
    let mut left=n;
    while left>0 {
        let used=limit.min(left);
        assert_eq!(s.advance(0,false,0,limit),Ok(progress(used)));
        left-=used;
        assert_eq!(s.pending(0),Ok(left+4));
        assert_eq!(s.lookup(0,0,&a),Ok(0));
    }
    assert_eq!(s.advance(0,false,0,256),Ok((4u64<<32)|17));
    // Simulate a callback that obtains another hold and releases it directly.
    assert_eq!(s.retain(0,0),Ok(true));
    assert_eq!(s.advance(0,true,0,1),Ok(1));
    assert_eq!(s.pending(0),Ok(3));
    assert_eq!(s.advance(0,false,0,256),Ok(progress(2)));
    assert_eq!(s.count(0),Ok(0));
    assert_eq!(s.pending(0),Ok(1));
    assert_eq!(s.advance(0,false,0,256),Ok(2));
    assert_eq!(s.pending(0),Ok(1));
    assert_eq!(unsafe {allocation_attempts()},0);
    unsafe { refuse(0) };
}

// @ref LLP 0035#retaining-a-space-without-edges — a second hold must
// keep exactly the linked children alive after the first release.
fn retain_edges(flags: u64) {
    let mut s=Session::new(1).unwrap();
    s.create(0).unwrap();
    let mut key=[0u64;9];
    key[0]=flags|0xffff_fffc;
    assert_eq!(s.exclusion_intern(0,&[1]),Ok(0));
    assert_eq!(s.token_intern(0,&[2]),Ok(0));
    assert_eq!(s.intern(0,23,&key),Ok(0));
    unsafe { refuse(1) };
    assert_eq!(s.retain(0,0),Ok(true));
    assert_eq!(unsafe {allocation_attempts()},0);
    unsafe { refuse(0) };
    assert_eq!(s.exclusion_release(0,0),Ok(if flags&1!=0 {1} else {2}));
    assert_eq!(s.token_release(0,0),Ok(if flags&2!=0 {1} else {2}));
    for remaining in [1,0] {
        assert_eq!(s.advance(0,true,0,1),Ok(1));
        assert_eq!(s.count(0),Ok(remaining));
        assert_eq!(s.pending(0),Ok(flags.count_ones()));
        for _ in 0..flags.count_ones() {
            assert_eq!(s.advance(0,false,0,1),Ok(1));
        }
        let length=|bit: u64| if remaining==1 && flags&bit!=0 {1} else {u32::MAX};
        assert_eq!(s.exclusion_length(0,0),Ok(length(1)));
        assert_eq!(s.token_length(0,0),Ok(length(2)));
    }
    assert_eq!(s.retain(0,0),Ok(false));
}

// @ref LLP 0035#profiles-of-space-retention — the same ID and row in
// two slots can take different paths. The linked hold must stay local.
fn independent_slots() {
    use host::Error;
    let mut s=Session::new(2).unwrap();
    let mut linked=[0;9];
    linked[0]=3;
    for slot in 0..2 {
        s.create(slot).unwrap();
        assert_eq!(s.exclusion_intern(slot,&[7]),Ok(0));
        assert_eq!(s.token_intern(slot,&[8]),Ok(0));
        let key=if slot==0 { [0;9] } else { linked };
        assert_eq!(s.intern(slot,11,&key),Ok(0));
    }
    unsafe { refuse(1) };
    for slot in [1,0,1] {
        assert_eq!(s.retain(slot,0),Ok(true));
    }
    assert_eq!(s.retain(2,0),Err(Error::Bounds));
    assert_eq!(s.exclusion_release(0,0),Ok(2));
    assert_eq!(s.token_release(0,0),Ok(2));
    assert_eq!(s.exclusion_release(1,0),Ok(1));
    assert_eq!(s.token_release(1,0),Ok(1));
    for remaining in [1,0] {
        assert_eq!(s.advance(0,true,0,1),Ok(1));
        assert_eq!(s.count(0),Ok(remaining));
        assert_eq!(s.pending(0),Ok(0));
    }
    s.destroy(0).unwrap();
    assert_eq!(s.retain(0,0),Err(Error::Closed));
    assert_eq!(unsafe {allocation_attempts()},0);
    unsafe { refuse(0) };
    for live in [true,true,false] {
        assert_eq!(s.advance(1,true,0,1),Ok(1));
        assert_eq!(s.pending(1),Ok(2));
        for _ in 0..2 { assert_eq!(s.advance(1,false,0,1),Ok(1)); }
        let len=if live {1} else {u32::MAX};
        assert_eq!(s.exclusion_length(1,0),Ok(len));
        assert_eq!(s.token_length(1,0),Ok(len));
        assert_eq!(s.count(1),Ok(u32::from(live)));
    }
}

// @ref LLP 0035#looking-up-live-constraint-ids — a retired row may still
// have its old ID, and a live ID may be in a different in-bounds row.
fn displaced_ids() {
    let mut s=Session::new(1).unwrap();
    s.create(0).unwrap();
    let mut key=[0u64;9];
    assert_eq!(s.intern(0,3,&key),Ok(0));
    assert_eq!(s.advance(0,true,0,1),Ok(1));
    for next in 1..=130u32 {
        let mut out=[11;9];
        assert_eq!(s.read(0,0,&mut out),Ok(false));
        assert_eq!(out,[11;9]);
        assert_eq!(s.retain(0,0),Ok(false));
        assert_eq!(s.advance(0,true,0,1),Ok(2));
        key[8]=u64::from(next);
        assert_eq!(s.intern(0,3,&key),Ok(next));
    }
    unsafe { refuse(1) };
    for id in 1..=130u32 {
        let mut out=[0;9];
        assert_eq!(s.read(0,id,&mut out),Ok(true));
        assert_eq!(out[8],u64::from(id));
        assert_eq!(s.retain(0,id),Ok(true));
        assert_eq!(s.advance(0,true,id,1),Ok(1));
        assert_eq!(s.lookup(0,3,&out),Ok(id));
        assert_eq!(s.advance(0,true,id,1),Ok(1));
        assert_eq!(s.retain(0,id),Ok(false));
    }
    assert_eq!(s.count(0),Ok(0));
    assert_eq!(unsafe {allocation_attempts()},0);
    unsafe { refuse(0) };
}

// @ref LLP 0035#queue-helper-placement — grow and trim around a live
// prefix. Host tags stop each advance even when its budget is larger.
fn wrapped_queues() {
    let mut s = Session::new(2).unwrap();
    s.create(0).unwrap();
    s.create(1).unwrap();
    let mut ranges = [0u32..0, 0x8000_0000..0x8000_0000];
    for (add, keep) in [(31, 9), (93, 3), (249, 26), (993, 17), (62, 1), (33, 0)] {
        for (index, ids) in ranges.iter_mut().enumerate() {
            let slot = index as u32;
            for _ in 0..add + slot {
                assert_eq!(s.append(slot, 4 + ids.end % 3, ids.end), Ok(true));
                ids.end += 1;
            }
            assert_eq!(s.pending(slot), Ok(ids.end - ids.start));
            unsafe { refuse(1) };
            while ids.end - ids.start > keep {
                let id = ids.start;
                let expected = (u64::from(4 + id % 3) << 32) | u64::from(id);
                assert_eq!(s.advance(slot, false, 0, 0), Ok(0));
                assert_eq!(s.advance(slot, false, 0, 256), Ok(expected));
                ids.start += 1;
                assert_eq!(s.pending(slot), Ok(ids.end - ids.start));
            }
            assert_eq!(unsafe { allocation_attempts() }, 0);
            unsafe { refuse(0) };
        }
    }
}

fn main() {
    wrapped_queues();
    assert_eq!(unsafe { allocated() }, 0);
    independent_slots();
    assert_eq!(unsafe {allocated()},0);
    displaced_ids();
    assert_eq!(unsafe {allocated()},0);
    for flags in 0..4 {
        retain_edges(flags);
        assert_eq!(unsafe {allocated()},0);
    }
    for n in [1,30,31,32,61,62,63,247,248,249,511,1025] {
        for budget in [1,2,31,32,255,256] {
            trial(n,budget);
            assert_eq!(unsafe {allocated()},0);
        }
    }
}
"#;
    let contiguous = emit_owner(&m, &owner, EmitOptions::default()).unwrap();
    run_binding(contiguous, "repeated-releases", driver);
    let paged = emit_paged_owner(&m, &owner, EmitOptions::default()).unwrap();
    run_binding(paged, "paged-repeated-releases", driver);
}

// @ref LLP 0035#consecutive-retirements — only a host that owns every
// claim can offer snapshots. Keep these methods off the claim-table API.
#[test]
fn consecutive_fragment_releases_validate_each_row_and_keep_fifo_order() {
    let graph = include_str!("../../../../examples/layout_graph.lsrk");
    let (helpers, _) = graph.split_once("record Claim:").unwrap();
    let owner = &graph[graph.find("owner LayoutGraph:").unwrap()..];
    // Replace the claim methods together with their leading comments.
    let (before_claims, _) = owner.split_once("\tfn fragment_new(").unwrap();
    let counter = owner
        .lines()
        .find(|s| s.starts_with("\tfragment_next:"))
        .unwrap();
    let shared = &owner[owner.find("\tbuckets:").unwrap()..before_claims.rfind("\n\n").unwrap()];
    let tail = &owner[owner.find("\tfn pending()").unwrap()..];
    let page = include_str!("page_queue.lsrk.in");
    let batch = include_str!("../../../../examples/fragment_batch.lsrk");
    let (planner, _) = batch.split_once("// Standalone entry").unwrap();
    let step = include_str!("live_step.lsrk.in");
    let source = format!(
        "{helpers}{planner}{step}\nowner LayoutGraph:\n{counter}\n{shared}\n\n{page}\n{tail}"
    );
    let (beam, owner) = host_owner(&source, "LayoutGraph").unwrap();
    let mut m = elaborate_source("layout_graph", &beam);
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    // @ref LLP 0035#interleaved-chunk-heads — prove the row accesses
    // independently of the runtime check for the current queue cell.
    let check_turn = |m: &mut laser_ir::IrModule| {
        let report = verify_module(m);
        assert!(report.certify_ok);
        let reserve = report
            .functions
            .iter()
            .find(|f| f.fn_name.ends_with("call_fragment_reserve"))
            .unwrap();
        assert!(reserve.certified_no_alloc);
        assert_eq!(reserve.checks_total, reserve.checks_deleted);
        let turn = report
            .functions
            .iter()
            .find(|f| f.fn_name.ends_with("call_turn_chunks"))
            .unwrap();
        assert!(turn.certified_no_alloc);
        turn.checks_total - turn.checks_deleted
    };
    let remaining = check_turn(&mut m);
    assert!(remaining <= 1, "unexpected unresolved checks: {remaining}");
    let weak = source.replace("if at>last: return i", "if at>rows.len: return i");
    assert_ne!(source, weak);
    let (weak, _) = host_owner(&weak, "LayoutGraph").unwrap();
    let mut unchecked = elaborate_source("layout_graph", &weak);
    assert!(!unchecked.has_errors(), "{:?}", unchecked.diagnostics);
    assert!(check_turn(&mut unchecked) > remaining);
    let driver = r#"
use host::Session;
unsafe extern "C" {
    fn allocated() -> i32;
    fn refuse(n: i32);
    fn allocation_attempts() -> i32;
}

// @ref LLP 0035#live-child-cursors — one borrower advances live slots.
// Two lists share a head. The second must see the first write.
fn live_cursors() {
    let mut s=Session::new(1).unwrap();
    s.create(0).unwrap();
    let (a,b)=(26u32,42u32);
    for tag in [a,b] {assert_eq!(s.schedule_fragment(0,7,tag),Ok(1));}
    assert_eq!(s.append(0,4,99),Ok(true));
    let mut claims=[7,4,2, 8,2,0];
    let mut tracks=[0;132];
    tracks[..8].copy_from_slice(&[0,3,7,0,7,0,8,1]);
    tracks[66..72].copy_from_slice(&[0,2,7,0,8,1]);
    unsafe {refuse(1)};
    assert_eq!(s.walk_live(0,0,&mut claims,&mut tracks),Ok(0));
    assert_eq!(s.walk_live(0,256,&mut claims,&mut tracks),Ok(2));
    assert_eq!(claims,[7,2,1, 8,2,1]);
    assert_eq!((tracks[0],tracks[66]),(1,1));
    assert_eq!(s.advance(0,false,0,1),Ok((4u64<<32)|99));
    assert_eq!(s.walk_live(0,1,&mut claims,&mut tracks),Ok(1));
    assert_eq!(claims,[7,1,0, 8,2,2]);
    assert_eq!((tracks[0],tracks[66]),(2,1));
    // Final references still go through the host retirement path.
    assert_eq!(s.walk_live(0,256,&mut claims,&mut tracks),Ok(0));
    assert_eq!(s.advance(0,false,0,1),Ok((u64::from(b)<<32)|8));
    assert_eq!(s.complete(0,b,0,0,0,0,0,&mut claims[3..]),Ok(1));
    assert_eq!(s.advance(0,false,0,1),Ok((u64::from(a)<<32)|8));
    assert_eq!(unsafe {allocation_attempts()},0);
    unsafe {refuse(0)};
}

// A reused claim cannot receive a ticket left over from the old ID.
// After a fatal result the host drops the store, even on partial progress.
fn stale_cursor(next: [u32;3]) {
    let mut s=Session::new(1).unwrap();
    s.create(0).unwrap();
    for tag in [26,42] {assert_eq!(s.schedule_fragment(0,3,tag),Ok(1));}
    // The old ID may name another live slot or equal the link to
    // the next vacant row. Neither gives the successor a live hold.
    let mut claims=[0;27];
    claims[..6].copy_from_slice(&[3,3,2, next[0],next[1],next[2]]);
    claims[24]=u32::MAX;
    let mut tracks=[0;132];
    tracks[..6].copy_from_slice(&[0,2,3,0,3,0]);
    tracks[66..72].copy_from_slice(&[0,2,3,0,8,1]);
    assert_eq!(s.walk_live(0,2,&mut claims,&mut tracks),Ok(u32::MAX));
    assert_eq!((tracks[0],tracks[66]),(1,0));
    assert_eq!(claims[..3],[3,2,2]);
    assert_eq!(claims[3..6],next);
}

// @ref LLP 0035#interleaved-chunk-heads — the host may see later chunks
// beyond an intervening scalar job. Only the graph can commit a prefix.
fn interleaved() {
    let mut s=Session::new(1).unwrap();
    s.create(0).unwrap();
    assert_eq!(s.intern(0,0,&[0;9]),Ok(0));
    for _ in 0..2 {assert_eq!(s.retain(0,0),Ok(true));}
    for id in [0,2,4] {assert_eq!(s.schedule_fragment(0,id,10),Ok(1));}
    assert_eq!(s.append(0,4,99),Ok(true));
    assert_eq!(s.schedule_fragment(0,6,10),Ok(1));
    unsafe {refuse(1)};
    let mut pairs=[0,3,2,1,1,0, 2,2,1,3,2,0, 4,2,1,5,1,0, 6,2,1,7,1,0];
    let before=pairs;
    assert_eq!(s.turn_chunks(0,&mut pairs[..23]),Ok(0));
    assert_eq!(pairs,before);
    // The third successor overlaps the head of the first pair.
    pairs[15]=0;
    assert_eq!(s.turn_chunks(0,&mut pairs),Ok(2));
    assert_eq!(pairs[..12],[0,2,1,1,1,1, 2,1,0,3,2,1]);
    pairs[15]=5;
    assert_eq!(pairs[12..],before[12..]);
    assert_eq!(s.turn_chunks(0,&mut pairs[12..]),Ok(1));
    assert_eq!(pairs[12..18],[4,1,0,5,1,1]);
    assert_eq!(pairs[18..],before[18..]);
    assert_eq!(s.advance(0,false,0,1),Ok((4u64<<32)|99));
    assert_eq!(s.turn_chunks(0,&mut pairs[18..]),Ok(1));
    assert_eq!(pairs[18..],[6,1,0,7,1,1]);
    assert_eq!(s.pending(0),Ok(4));
    for (i,id) in [1,3,5,7].into_iter().enumerate() {
        assert_eq!(s.advance(0,false,0,1),Ok((10u64<<32)|id as u64));
        let row=&mut pairs[i*6+3..i*6+6];
        assert_eq!(s.complete(0,10,0,0,0,0,0,row),Ok(if id==3 {1}else{2}));
    }
    assert_eq!(s.pending(0),Ok(3));
    for _ in 0..3 {assert_eq!(s.advance(0,false,0,1),Ok(1));}
    assert_eq!(s.pending(0),Ok(0));
    assert_eq!(s.count(0),Ok(0));
    assert_eq!(unsafe {allocation_attempts()},0);
    unsafe {refuse(0)};
}

// @ref LLP 0035.002#profile-feedback-for-the-checked-owner — most
// cursor steps preserve the current child. A final release can still
// enqueue both the next child and a line handle, with the space between.
fn surviving_and_retiring_cursors() {
    use std::collections::VecDeque;
    const WIDTH:u32=37;
    const END:u32=WIDTH*23;
    let mut s=Session::new(1).unwrap();
    s.create(0).unwrap();
    assert_eq!(s.intern(0,0,&[0;9]),Ok(0));
    for _ in 1..END { assert_eq!(s.retain(0,0),Ok(true)); }

    // Two traversals of the same IDs, with one hold per traversal.
    // Keep the updated counts between passes, including successor tickets.
    let mut rows:Vec<_>=(0..END).map(|id|[id,2,0]).collect();
    for count in [2,1] {
        let mut expected=VecDeque::new();
        for id in 0..WIDTH {
            assert_eq!(s.schedule_fragment(0,id,10),Ok(1));
            rows[id as usize][2]=1;
            expected.push_back((10u32,id));
        }
        while let Some((tag,id))=expected.pop_front() {
            assert_eq!(s.pending(0),Ok(expected.len() as u32+1));
            let work=if tag==1 {1} else {(u64::from(tag)<<32)|u64::from(id)};
            assert_eq!(s.advance(0,false,0,1),Ok(work));
            if tag!=10 {continue;}
            let next=id+WIDTH;
            let line=0x4000+id;
            let mut pair=[0;6];
            pair[..3].copy_from_slice(&rows[id as usize]);
            assert_eq!(pair[..3],[id,count,1]);
            let more=next<END;
            let flags=4*u32::from(count==1) | 16*u32::from(more);
            if more {
                pair[3..].copy_from_slice(&rows[next as usize]);
                assert_eq!(pair[3..],[next,count,0]);
                if count==1 && id%WIDTH==0 {
                    // A fully assigned successor cannot fund this transfer.
                    pair[5]=1;
                    let before=pair;
                    assert_eq!(s.complete(0,10,flags,0,0,0,line,&mut pair),Ok(4));
                    assert_eq!(pair,before);
                    assert_eq!(s.pending(0),Ok(expected.len() as u32+1));
                    assert_eq!(s.advance(0,false,0,1),Ok(work));
                    pair[5]=0;
                }
            }
            let len=if more {6} else {3};
            assert_eq!(s.complete(0,10,flags,0,0,0,line,&mut pair[..len]),Ok(3-count));
            assert_eq!(pair[..3],[id,count-1,0]);
            rows[id as usize].copy_from_slice(&pair[..3]);
            if more {
                assert_eq!(pair[3..],[next,count,1]);
                rows[next as usize].copy_from_slice(&pair[3..]);
                expected.push_back((10,next));
            }
            if count==1 {
                expected.push_back((1,0));
                expected.push_back((5,line));
            }
        }
        assert_eq!(s.pending(0),Ok(0));
        assert!(rows.iter().all(|row|row[1..]==[count-1,0]));
        assert_eq!(s.count(0),Ok(count-1));
    }
}

// @ref LLP 0035#reserving-child-references — a retiring head frees
// one cell. Its space, continuation and four children need six.
// With four cells spare, omitting the continuation breaks atomicity.
fn retiring_cursor(count: u32) -> bool {
    let mut s=Session::new(1).unwrap();
    s.create(0).unwrap();
    assert_eq!(s.intern(0,0,&[0;9]),Ok(0));
    assert_eq!(s.schedule_fragment(0,40,10),Ok(1));
    for i in 1..count { assert_eq!(s.append(0,4,i),Ok(true)); }
    let mut rows=[40,1,1, 41,2,0, 50,2,0, 51,2,0, 52,2,0, 53,2,0];
    let before=rows;
    unsafe { refuse(1) };
    let result=s.complete(0,10,16,0,0,0,0,&mut rows);
    unsafe { refuse(0) };
    if result==Ok(3) {
        assert_eq!(rows,before);
        assert_eq!(s.pending(0),Ok(count));
        assert_eq!(s.advance(0,false,0,1),Ok((10u64<<32)|40));
        assert_eq!(s.complete(0,10,16,0,0,0,0,&mut rows),Ok(2));
    } else {
        assert_eq!(result,Ok(2));
    }
    assert_eq!(s.pending(0),Ok(count+5));
    assert_eq!(&rows[..3],&[40,0,0]);
    for i in 1..count {
        assert_eq!(s.advance(0,false,0,1),Ok((4u64<<32)|u64::from(i)));
    }
    for (i,row) in rows[3..].chunks_exact_mut(3).enumerate() {
        let (tag,id)=if i==0 {(10,41)} else {(9,49+i as u32)};
        assert_eq!(row,&[id,2,1]);
        assert_eq!(s.advance(0,false,0,1),Ok((u64::from(tag)<<32)|u64::from(id)));
        assert_eq!(s.complete(0,tag,0,0,0,0,0,row),Ok(1));
        assert_eq!(row,&[id,1,0]);
        if i==0 {
            assert_eq!(s.lookup(0,0,&[0;9]),Ok(0));
            assert_eq!(s.advance(0,false,0,1),Ok(1));
            assert_eq!(s.lookup(0,0,&[0;9]),Ok(u32::MAX));
        }
    }
    assert_eq!(s.pending(0),Ok(0));
    result==Ok(3)
}

// @ref LLP 0035#continuing-a-child-list — the new ticket is behind
// existing work, including when the same child appears twice in a row.
fn continuation() {
    let mut s=Session::new(1).unwrap();
    s.create(0).unwrap();
    assert_eq!(s.intern(0,0,&[0;9]),Ok(0));
    let head=u32::MAX-1;
    let child=42;
    assert_eq!(s.schedule_fragment(0,head,10),Ok(1));
    for i in 0..30 { assert_eq!(s.append(0,4,i),Ok(true)); }
    unsafe { refuse(1) };
    for (mut rows,status) in [
        ([head,2,0,child,1,1],0),
        ([head,2,1,child,0,0],0),
        ([head,2,1,u32::MAX,1,0],0),
        ([head,2,1,child,1,1],4),
        ([head,2,1,head,2,0],0),
        ([head,2,2,head,2,2],4),
    ] {
        let before=rows;
        assert_eq!(s.complete(0,10,16,0,0,0,0,&mut rows),Ok(status));
        assert_eq!(rows,before);
        assert_eq!(s.pending(0),Ok(31));
        assert_eq!(s.advance(0,false,0,1),Ok((10u64<<32)|u64::from(head)));
    }
    let mut rows=[head,2,1,child,2,0];
    assert_eq!(s.complete(0,10,16,0,0,0,0,&mut rows),Ok(1));
    assert_eq!(rows,[head,1,0,child,2,1]);
    assert_eq!(s.pending(0),Ok(31));
    for i in 0..30 { assert_eq!(s.advance(0,false,0,256),Ok((4u64<<32)|i)); }
    rows.copy_within(3..6,0);
    assert_eq!(s.complete(0,10,16,0,0,0,0,&mut rows),Ok(1));
    assert_eq!(rows,[child,1,1,child,1,1]);
    assert_eq!(s.pending(0),Ok(1));
    assert_eq!(s.complete(0,10,0,0,0,0,0,&mut rows[..3]),Ok(2));
    assert_eq!(rows[..3],[child,0,0]);
    assert_eq!(s.advance(0,false,0,1),Ok(1));
    assert_eq!(s.pending(0),Ok(0));
    assert_eq!(s.lookup(0,0,&[0;9]),Ok(u32::MAX));
    assert_eq!(unsafe {allocation_attempts()},0);
    unsafe { refuse(0) };
}

fn trial(skip: u32) {
    let mut s=Session::new(1).unwrap();
    s.create(0).unwrap();
    for i in 0..skip { assert_eq!(s.append(0,4,i),Ok(true)); }
    let mut rows=Vec::new();
    for i in 0..16 {
        let mut data=[0;9];
        data[8]=u64::from(i);
        assert_eq!(s.intern(0,0,&data),Ok(i));
        if i==7 { assert_eq!(s.append(0,6,19),Ok(true)); }
        assert_eq!(s.schedule_fragment(0,240+i,8),Ok(1));
        rows.extend([1,1,i]);
    }
    let pad=(31-(skip+17)%31)%31;
    for i in 0..pad { assert_eq!(s.append(0,5,i),Ok(true)); }
    unsafe { refuse(1) };
    for i in 0..skip { assert_eq!(s.advance(0,false,0,1),Ok((4u64<<32)|u64::from(i))); }
    // @ref LLP 0035#calls-in-complete-layouts — peeking at a fragment
    // cannot spend the host's ticket, even at a ring boundary.
    let queued=s.pending(0).unwrap();
    assert_eq!(s.advance(0,false,0,0),Ok(0));
    for limit in [1,2,255,256] {
        assert_eq!(s.advance(0,false,0,limit),Ok((8u64<<32)|240));
        assert_eq!(s.pending(0),Ok(queued));
    }
    assert_eq!(s.retire_prefix(0,240,&rows[..47]),Ok(0));
    assert_eq!(s.retire_prefix(0,240,&[1;51]),Ok(0));
    assert_eq!(s.retire_prefix(0,239,&rows),Ok(0));
    rows[10]=0;
    assert_eq!(s.retire_prefix(0,240,&rows),Ok(3));
    assert_eq!(s.retire_prefix(0,240,&rows),Ok(0));
    assert_eq!(s.advance(0,false,0,256),Ok((8u64<<32)|243));
    rows[10]=1;
    rows[9]=2;
    assert_eq!(s.retire_prefix(0,243,&rows[9..]),Ok(0));
    rows[9]=1;
    assert_eq!(s.retire_prefix(0,243,&rows[9..]),Ok(4));
    assert_eq!(s.advance(0,false,0,1),Ok((6u64<<32)|19));
    // Same head, but a proposal crossing the page must fail as a whole.
    assert_eq!(s.retire_prefix(0,247,&rows[18..]),Ok(0));
    assert_eq!(s.retire_prefix(0,247,&rows[21..]),Ok(9));
    for i in 0..pad { assert_eq!(s.advance(0,false,0,1),Ok((5u64<<32)|u64::from(i))); }
    for i in 0..16 {
        let mut data=[0;9];
        data[8]=u64::from(i);
        assert_eq!(s.lookup(0,0,&data),Ok(i));
        assert_eq!(s.advance(0,false,0,1),Ok(1));
        assert_eq!(s.lookup(0,0,&data),Ok(u32::MAX));
    }
    assert_eq!(s.pending(0),Ok(0));
    // A chunk cursor has a different origin. A prefix for the same
    // numeric ID must leave its full work word at the head.
    let id=u32::MAX-1;
    assert_eq!(s.schedule_fragment(0,id,10),Ok(1));
    for _ in 0..2 {
        assert_eq!(s.retire_prefix(0,id,&[1,1,0]),Ok(0));
        assert_eq!(s.advance(0,false,0,1),Ok((10u64<<32)|u64::from(id)));
        assert_eq!(s.pending(0),Ok(1));
    }
    assert_eq!(unsafe {allocation_attempts()},0);
    unsafe { refuse(0) };
}

// Rejected ranges leave the same first ID available. Slots advance
// independently, including a partial last range ending at the sentinel.
fn reservations() {
    let mut s=Session::new(2).unwrap();
    for i in 0..2 {s.create(i).unwrap();}
    unsafe {refuse(1)};
    let end=u32::MAX;
    for i in 0..2 {
        assert_eq!(s.fragment_reserve(i,0,0),Ok(false));
        assert_eq!(s.fragment_reserve(i,1,256),Ok(false));
        assert_eq!(s.fragment_reserve(i,0,256),Ok(true));
        for (first,limit) in [(0,256),(255,257),(256,255),(256,256),(257,end)] {
            assert_eq!(s.fragment_reserve(i,first,limit),Ok(false));
        }
        assert_eq!(s.fragment_reserve(i,256,end-255),Ok(true));
        assert_eq!(s.fragment_reserve(i,end-255,end),Ok(true));
        for (first,limit) in [(end,end),(end,0),(0,1),(end-1,end)] {
            assert_eq!(s.fragment_reserve(i,first,limit),Ok(false));
        }
    }
    assert_eq!(unsafe {allocation_attempts()},0);
    unsafe {refuse(0)};
}

// @ref LLP 0039.005.000#consumer-theorem — both IDs can have a legal
// ticket count and still own the wrong ticket after queue publication.
fn ticket_commits() {
    let mut s=Session::new(1).unwrap();
    s.create(0).unwrap();
    assert_eq!(s.intern(0,0,&[0;9]),Ok(0));
    assert_eq!(s.schedule_fragment(0,7,10),Ok(1));
    assert_eq!(s.append(0,4,42),Ok(true));
    // The helper would accept both successors. A surviving owner can
    // publish just the continuation. Neither refusal may consume the front.
    let mut rows=[7,3,1, 7,3,1, 8,1,0, 77];
    let before=rows;
    for (origin,flags) in [(8,0),(10,16)] {
        assert_eq!(s.complete(0,origin,flags,0,0,0,0,&mut rows[..9]),Ok(0));
        assert_eq!(rows,before);
        assert_eq!(s.pending(0),Ok(2));
        assert_eq!(s.advance(0,false,0,1),Ok((10u64<<32)|7));
    }
    assert_eq!(s.complete(0,10,16,0,0,0,0,&mut rows[..6]),Ok(1));
    assert_eq!(rows,[7,2,1, 7,2,1, 8,1,0, 77]);
    assert_eq!(s.pending(0),Ok(2));
    assert_eq!(s.advance(0,false,0,1),Ok((4u64<<32)|42));
    assert_eq!(s.advance(0,false,0,1),Ok((10u64<<32)|7));
    assert_eq!(s.complete(0,10,16,0,0,0,0,&mut rows[3..9]),Ok(1));
    assert_eq!(rows,[7,2,1, 7,1,0, 8,1,1, 77]);
    assert_eq!(s.pending(0),Ok(1));
    assert_eq!(s.advance(0,false,0,1),Ok((10u64<<32)|8));
    assert_eq!(s.complete(0,10,0,0,0,0,0,&mut rows[6..9]),Ok(2));
    assert_eq!(rows,[7,2,1, 7,1,0, 8,0,0, 77]);
    assert_eq!(s.advance(0,false,0,1),Ok(1));
    assert_eq!(s.pending(0),Ok(0));
}

fn repeated_child() {
    let mut s=Session::new(1).unwrap();
    s.create(0).unwrap();
    assert_eq!(s.intern(0,0,&[0;9]),Ok(0));
    let mut other=[0;9];
    other[8]=1;
    assert_eq!(s.intern(0,1,&other),Ok(1));
    assert_eq!(s.schedule_fragment(0,1,10),Ok(1));
    let max=u32::MAX;
    for (mut rows,code) in [
        ([1,5,1, 2,1,1, 2,9,0, 77],4),
        ([1,5,1, 2,9,0, 2,1,1, 77],0),
        ([1,1,1, 2,max,max, 2,max,max, 77],4),
    ] {
        let before=rows;
        assert_eq!(s.complete(0,10,0,0,0,0,0,&mut rows[..9]),Ok(code));
        assert_eq!(rows,before);
        assert_eq!(s.pending(0),Ok(1));
        assert_eq!(s.advance(0,false,0,1),Ok((10u64<<32)|1));
    }
    let mut rows=[1,1,1, 3,2,0, 3,2,0, 77];
    assert_eq!(s.complete(0,10,0,0,0,0,0,&mut rows[..9]),Ok(2));
    assert_eq!(rows,[1,0,0, 3,2,2, 3,2,2, 77]);
    assert_eq!(s.pending(0),Ok(3));
    assert_eq!(s.advance(0,false,0,1),Ok(1));
    assert_eq!(s.lookup(0,0,&[0;9]),Ok(u32::MAX));
    // Spend the newly committed snapshot twice, never the stale duplicate.
    for (pending,status,left) in [(2,1,1),(1,2,0)] {
        assert_eq!(s.pending(0),Ok(pending));
        assert_eq!(s.advance(0,false,0,1),Ok((9u64<<32)|3));
        assert_eq!(s.complete(0,9,0,1,0,0,0,&mut rows[3..6]),Ok(status));
        assert_eq!(rows,[1,0,0, 3,left,left, 3,2,2, 77]);
    }
    assert_eq!(s.advance(0,false,0,1),Ok(1));
    assert_eq!(s.pending(0),Ok(0));
    assert_eq!(s.count(0),Ok(0));
}

fn main() {
    ticket_commits();
    assert_eq!(unsafe {allocated()},0);
    repeated_child();
    assert_eq!(unsafe {allocated()},0);
    reservations();
    assert_eq!(unsafe {allocated()},0);
    live_cursors();
    assert_eq!(unsafe {allocated()},0);
    stale_cursor([9,1,0]);
    assert_eq!(unsafe {allocated()},0);
    stale_cursor([8,0,0]);
    assert_eq!(unsafe {allocated()},0);
    surviving_and_retiring_cursors();
    assert_eq!(unsafe {allocated()},0);
    interleaved();
    assert_eq!(unsafe {allocated()},0);
    continuation();
    assert_eq!(unsafe {allocated()},0);
    for spare in [0,4] {
        // The contiguous and paged backends reach heap growth at different sizes.
        assert!((1..=64).any(|blocks|retiring_cursor(31*blocks-spare)));
        assert_eq!(unsafe {allocated()},0);
    }
    for skip in [0,14,29,31,61,62,124,233] {
        trial(skip);
        assert_eq!(unsafe {allocated()},0);
    }
}
"#;
    pilot_ticket_owner(&source);
    for force_all_checks in [false, true] {
        let options = EmitOptions {
            force_all_checks,
            ..Default::default()
        };
        let regular = emit_owner(&m, &owner, options).unwrap();
        run_binding(regular, "fragment-prefix", driver);
    }
    let paged = emit_paged_owner(&m, &owner, EmitOptions::default()).unwrap();
    run_binding(paged, "paged-fragment-prefix", driver);
}

// Pilot can run a local owner. Native allocation refusal and session teardown
// are exercised separately by the Rust driver above.
fn pilot_ticket_owner(source: &str) {
    use laser_pilot::{ExecOutcome, PilotState, Val};
    let client = r#"
fn ticket_owner(flags: u32, key: Slice[u64], edit rows: Slice[u32], edit pending: Slice[u32]) -> u32:
	facets no_gc, fuel
	var g: LayoutGraph=LayoutGraph()
	if g.intern(hash: 0, data: key)!=0: return 98
	if g.schedule_fragment(id: rows[0], tag: 10)!=1: return 99
	let status=g.complete(origin: 10, flags:, space: 0, exclusion: 0, token: 0, line: 0, edit rows:)
	pending[0]=g.pending()
	return status
"#;
    let beam = laser_syntax::compact::lower(&format!("{source}\n{client}")).unwrap();
    let m = elaborate_source("ticket_owner", &beam);
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    let cases: &[(u32, &[u32], u32, &[u32], u32)] = &[
        (16, &[7, 2, 1, 8, 1, 0], 1, &[7, 1, 0, 8, 1, 1], 1),
        (16, &[7, 3, 1, 7, 3, 1], 1, &[7, 2, 1, 7, 2, 1], 1),
        (
            16,
            &[7, 3, 1, 7, 3, 1, 8, 1, 0],
            0,
            &[7, 3, 1, 7, 3, 1, 8, 1, 0],
            1,
        ),
        (
            0,
            &[1, 1, 1, 3, 2, 0, 3, 2, 0],
            2,
            &[1, 0, 0, 3, 2, 2, 3, 2, 2],
            3,
        ),
        (
            0,
            &[1, 1, 1, 3, 1, 0, 3, 1, 0],
            4,
            &[1, 1, 1, 3, 1, 0, 3, 1, 0],
            1,
        ),
    ];
    let slice = |s: &[u32]| Val::Slice(s.iter().map(|&v| Val::Int(v.into())).collect());
    for &(flags, before, code, after, pending) in cases {
        let mut args = [
            Val::Int(flags.into()),
            slice(&[0; 9]),
            slice(before),
            slice(&[0]),
        ];
        let result = PilotState::new(&m, 5000).eval_fn("ticket_owner", &mut args);
        assert_eq!(
            result,
            ExecOutcome::Return(Val::Int(code.into())),
            "{before:?}"
        );
        assert_eq!(args[2], slice(after));
        assert_eq!(args[3], slice(&[pending]));
    }
}
