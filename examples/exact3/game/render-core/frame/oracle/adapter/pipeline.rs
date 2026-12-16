                    let step = k::rc_plan_step(MULTI, pass.color_only,
                        matches!(pass.target, PassTarget::View)).unwrap();
                    let step_colour = step && crate::StepPipelines::get(
                        slot.producer.step_pipelines(), batch.pipeline).color_only;
                    if !k::rc_plan_pipeline(FIXED, matches!(pass.target, PassTarget::Linear(..)),
                        pipeline.role == Role::Color, pipeline.linear, step, step_colour,
                        pass.color_only).unwrap() {
                        crate::refusal::pipeline_target(slot.registered.name);
                    }
                    for (_, texture, kind) in &pipeline.samples {
                        let tag = targets.get(names.loan(texture) as usize).map_or(0, |t| t.0.tag);
                        if !k::rc_plan_sample(tag, *kind == Sampled::Depth).unwrap() {
                            crate::refusal::pass_sample_kind(
                                pass.name, texture, crate::refusal::sampled_name(*kind));
                        }
                    }
