// The harness links this separately against both Cargo artifacts.
use exact_core_plan::{IntoPlan, PlanRef};
use exact_plan::builder::PlanBuilder;
use std::rc::Rc;
#[cfg(not(cp_adapted))]
use std::sync::Arc;
#[cfg(cp_adapted)]
use exact_core_plan::PlanRef as Arc;

#[test]
fn independent_holders_outlive_the_session_handle() {
    let builder = PlanBuilder::new(0, 0);
    let p = builder.plan();
    let made = PlanRef::new(p.clone());
    assert_eq!(PlanRef::strong_count(&made), 1);
    assert!(std::ptr::eq(made.as_ref(), &*made));
    drop(made);
    let owned = p.clone().into_plan();
    let loan = p.into_plan();
    assert_eq!(PlanRef::strong_count(&owned), 1);
    assert!(!std::ptr::eq(&*loan, p));
    let retained = (&owned).into_plan();
    assert!(Arc::ptr_eq(&owned, &retained));
    let mut moved = owned.into_plan();
    assert_eq!(Arc::strong_count(&moved), 2, "shared count mismatch");
    drop(retained);
    let rc = Rc::new((*moved).clone());
    let from_borrow = (&rc).into_plan();
    assert!(!std::ptr::eq(&*from_borrow, &*rc));
    let from_value = rc.into_plan();
    assert!(!Arc::ptr_eq(&from_borrow, &from_value));

    // These operations never enter IntoPlan. The original allocation
    // remains observable after make_mut splits the session's copy.
    let external = Arc::clone(&moved);
    let weak = Arc::downgrade(&external);
    let digest = external.kernel_schema_digest;
    PlanRef::make_mut(&mut moved).kernel_schema_digest ^= 1;
    assert_eq!(external.kernel_schema_digest, digest);
    assert!(!Arc::ptr_eq(&moved, &external));
    drop(moved);
    assert!(weak.upgrade().is_some());
    drop(external);
    assert!(weak.upgrade().is_none());
}

#[test]
fn weak_only_holder_is_disassociated_on_write() {
    let builder = PlanBuilder::new(0, 0);
    let mut local = builder.plan().into_plan();
    let weak = Arc::downgrade(&local);
    let digest = local.kernel_schema_digest;
    PlanRef::make_mut(&mut local).kernel_schema_digest ^= 1;
    assert!(weak.upgrade().is_none());
    assert_eq!(local.kernel_schema_digest, digest ^ 1);
}

#[test]
fn external_owner_can_release_on_another_thread() {
    let builder = PlanBuilder::new(0, 0);
    let local = builder.plan().into_plan();
    let external = Arc::clone(&local);
    let weak = Arc::downgrade(&local);
    drop(local);
    std::thread::spawn(move || {
        assert_eq!(Arc::strong_count(&external), 1);
        drop(external);
    })
    .join()
    .unwrap();
    assert!(weak.upgrade().is_none());
}

#[test]
fn wrong_program_has_no_kept_rows() {
    let links = exact_core_plan::KEYED_REGIONS.kept.unwrap();
    assert_eq!((links.rows)(&()), None);
}

#[test]
fn generated_holder_history() {
    use std::sync::Arc as Model;
    let builder = PlanBuilder::new(0, 0);
    let mut refs = vec![builder.plan().into_plan()];
    let mut model = vec![Model::new(refs[0].kernel_schema_digest)];
    let mut weak = Vec::new();
    let mut seed = 0x4f3a92u32;
    for step in 0..16384 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let i = (seed >> 8) as usize % refs.len();
        match seed >> 29 {
            0 | 1 if refs.len() < 24 => {
                refs.push(refs[i].clone());
                model.push(model[i].clone());
            }
            2 if refs.len() > 1 => {
                refs.swap_remove(i);
                model.swap_remove(i);
            }
            3 if weak.len() < 32 => {
                weak.push((Arc::downgrade(&refs[i]), Model::downgrade(&model[i])));
            }
            4 if !weak.is_empty() => {
                let j = (seed >> 2) as usize % weak.len();
                let (h, m) = weak.swap_remove(j);
                let pair = (h.clone().upgrade(), m.clone().upgrade());
                assert_eq!(pair.0.is_some(), pair.1.is_some(), "upgrade at {step}");
                if let (Some(a), Some(b)) = pair {
                    if refs.len() < 24 {
                        refs.push(a);
                        model.push(b);
                    }
                }
            }
            5 => {
                PlanRef::make_mut(&mut refs[i]).kernel_schema_digest ^= 1;
                *Model::make_mut(&mut model[i]) ^= 1;
            }
            _ => {}
        }
        let j = (seed >> 16) as usize % refs.len();
        let k = (seed & 255) as usize % refs.len();
        assert_eq!(refs[j].kernel_schema_digest, *model[j], "payload at {step}");
        assert_eq!(Arc::strong_count(&refs[j]), Model::strong_count(&model[j]), "count at {step}");
        assert_eq!(Arc::ptr_eq(&refs[j], &refs[k]), Model::ptr_eq(&model[j], &model[k]), "identity at {step}");
    }
}
