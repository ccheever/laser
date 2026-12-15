fn location_input(plan: &exact_plan::Plan) -> Packet {
    let mut p = Packet::default();
    routes(plan, &mut p);
    p
}
