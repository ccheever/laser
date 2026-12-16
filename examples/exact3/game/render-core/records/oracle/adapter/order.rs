pub(crate) type OrderHooks = k::RcOrderMode;
pub(crate) type PoseOrder = fn(u64, &Pose) -> u64;
pub(super) const PLAIN_ORDER: OrderHooks = OrderHooks { spatial: 0 };
pub(crate) const SPATIAL_ORDER: OrderHooks = OrderHooks { spatial: 1 };

pub(crate) fn reorder(
    slots: &k::RcSlotTable,
    index: u32,
    slot: &mut crate::renderer::Slot,
    scope: Scope,
    poses: &crate::renderer::PoseMap,
    end: bool,
) -> (u64, u64) {
    let route = k::rc_order_route(slots, slot.registered.header, index, *slot.store.edits).unwrap();
    let rule = slot.registered.pose_order;
    if route & 4 != 0 {
        assert!(rule.is_some(), "Y-only registration requires a pose rule");
    }
    match route {
        1 | 5 => slot
            .store
            .reorder_with::<false>(scope, |i| poses.get(i), rule, end),
        2 | 6 => slot
            .store
            .reorder_with::<true>(scope, |i| poses.get(i), rule, end),
        _ => unreachable!("uncommitted order slot"),
    }
}
