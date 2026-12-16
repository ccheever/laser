        let mut names = Names::default();
        let mut targets = Vec::<(k::RcPassTarget, bool)>::new();
        if !FIXED {
            check_depth(passes, pixels);
            for pass in passes {
                let name = pass.name;
                let [r, g, b, a] = pass.clear_color.unwrap_or_default().map(f32::to_bits);
                match k::rc_plan_clear(pass.clear_color.is_some(), r, g, b, a,
                                       pass.color_only, pass.role == Role::DepthOnly).unwrap() {
                    0 => (),
                    378 => crate::refusal::pass_clear_nonfinite(name),
                    259 => crate::refusal::pass_role_target(name, name),
                    _ => unreachable!(),
                }
                if let Some(rect) = pass.tile {
                    validate_tile_rect(name, pass.target.extent(pixels), rect);
                }
                let own = match pass.target {
                    PassTarget::View => None,
                    PassTarget::Color(target, [width, height])
                    | PassTarget::Depth(target, [width, height])
                    | PassTarget::Linear(target, [width, height]) => {
                        let tag = match pass.target {
                            PassTarget::Depth(..) => 1,
                            PassTarget::Color(..) => 2,
                            PassTarget::Linear(..) => 3,
                            _ => unreachable!(),
                        };
                        let id = names.loan(target);
                        let row = k::RcPassTarget {tag, name:id, width, height};
                        if targets.len() <= id as usize {
                            targets.resize(id as usize + 1, Default::default());
                        }
                        let (prior, bound) = &mut targets[id as usize];
                        let action = k::rc_plan_target(prior, row, pass.role == Role::DepthOnly,
                            pass.depth_from.is_some_and(|d| d != pass.target),
                            self.fault(RenderFault::TargetAliases), *bound).unwrap();
                        match action {
                            0 | 1 => *bound = action == 1,
                            259 => crate::refusal::pass_role_target(name, target),
                            260 => crate::refusal::pass_target_empty(name, target),
                            261 => crate::refusal::pass_target_redeclared(name, target),
                            _ => unreachable!(),
                        }
                        Some(target)
                    }
                };
                if pass.reads.len() > gpu::MAX_READS {
                    crate::refusal::pass_too_many_reads(name, gpu::MAX_READS);
                }
                let depth = pass.depth_from.unwrap_or(pass.target);
                for read in pass.reads {
                    let bound = targets.get(names.loan(read) as usize).is_some_and(|t| t.1);
                    match k::rc_plan_read(pass.role == Role::DepthOnly, own == Some(*read),
                        pass.color_only, matches!(depth, PassTarget::Depth(n, _) if n == *read),
                        bound).unwrap() {
                        0 => (),
                        1 => crate::refusal::pass_reads_own(name, read),
                        2 => crate::refusal::pass_reads_missing(name, read),
                        _ => unreachable!(),
                    }
                }
            }
        }
