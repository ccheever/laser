            let inline = cfg!(feature="inline-text");
            let mut op = crate::ah_k::ah_jm_begin(3, inline, !runs.is_empty()).unwrap();
            let mut array = ptr::null_mut();
            let mut metrics = None;
            loop {
                let ok = match op {
                    0 => return crate::jni_measure::fallback_metrics(style.font_size),
                    15 => { array = new_byte_array(env, runs); true }
                    16 => !raw::exception_pending(env),
                    17 => { clear_exception(env); true }
                    18 | 20 => { delete_local_ref(env, array); true }
                    19 => {
                        let mut ops = LiveJniMeasureOps {
                            env,
                            owner: self,
                            #[cfg(feature = "inline-text")]
                            runs: array,
                        };
                        metrics = Some(crate::jni_measure::guarded_measure(
                            &mut ops, text, style.font_size, style.font_weight, style.font_family,
                            style.font_style as u8 != 0, style.line_height.unwrap_or(0.0),
                            style.font_variant_numeric & 1 != 0, max_width,
                        ));
                        true
                    }
                    21 => return metrics.unwrap(),
                    _ => unreachable!(),
                };
                op = crate::ah_k::ah_jm_complete(op, inline, ok).unwrap();
            }
