#[allow(clippy::too_many_arguments)]
fn region_jobs(
    &mut self,
    kind: u32,
    tag: u32,
    value: &Expr,
    key_expr: Option<&Expr>,
    var: &str,
    index: Option<&str>,
    span: Span,
    parent: Option<NodesId>,
    arm: Option<ArmsId>,
    order: u32,
    scope: &Scope,
    locals: u16,
    limit: Option<crate::keyframes::Limit>,
) -> Result<(Vec<ArmsId>, Scope, Option<Scope>, Option<Option<String>>), LowerError> {
    use exact_plan::RegionKind;
    let mut jobs = [0; 9];
    let route = if kind == 0 {
        self.route_entry_var.is_some()
    } else {
        self.declared_routes.is_some()
    };
    let n = cl_ffi::ffi::cl_sharing_region(
        kind,
        self.origin.is_some(),
        self.sites.is_some(),
        route,
        &mut jobs,
    )
    .unwrap();
    let (mut subject, mut key, mut region, mut ty) = (None, None, None, None);
    let (mut inner, mut other, mut previous) = (scope.clone(), None, None);
    let mut arms = Vec::new();
    for &op in &jobs[..n as usize] {
        match op {
            1 => subject = Some(self.expr_code(value, scope, locals)?),
            2 | 3 => {
                let (body, t) = if op == 2 {
                    self.origin_subject(value, scope, locals)?
                } else {
                    self.typed_code(value, scope, locals)?
                };
                subject = Some(body);
                ty = Some(t);
            }
            4 => inner.push_each_of(var, index, ty.take().unwrap()),
            5 => key = Some(self.when_key(limit, value)),
            6 => key = Some(self.expr_code(key_expr.unwrap(), &inner, locals)?),
            7 => key = Some(self.b.constant(&exact_plan::Value::Unit)),
            8..=10 => {
                let (kind, count) = match op {
                    8 => (RegionKind::When, 2),
                    9 => (RegionKind::Each, 1),
                    _ => (RegionKind::Match, 2),
                };
                let (id, assigned) = self.b.region(
                    kind,
                    parent,
                    arm,
                    order,
                    subject.take().unwrap(),
                    key.take().unwrap(),
                    count,
                );
                region = Some(id);
                arms = assigned;
            }
            11 => self
                .origin
                .as_mut()
                .unwrap()
                .set_region(value, region.unwrap()),
            12 => self
                .sites
                .as_mut()
                .unwrap()
                .region(tag, span, self.components.active_instance),
            13..=15 => {
                if op == 14 {
                    inner.push_none();
                }
                if op == 15 {
                    inner.push_some_of(var, ty.take().unwrap());
                }
                self.arm_scopes.insert((tag, 0), (arms[0], inner.clone()));
            }
            16 => {
                let mut none = scope.clone();
                none.push_none();
                self.arm_scopes.insert((tag, 1), (arms[1], none.clone()));
                other = Some(none);
            }
            17 => {
                let routes = self.declared_routes.as_ref().unwrap();
                if crate::routes::is_stack_list(value, &routes.slot) {
                    previous = Some(self.route_entry_var.replace(var.to_owned()));
                }
            }
            18 => {
                previous = crate::routes::route_arm_match(value)
                    .map(|name| self.route_arm_name.replace(name))
            }
            _ => panic!("invalid region request"),
        }
    }
    Ok((arms, inner, other, previous))
}
