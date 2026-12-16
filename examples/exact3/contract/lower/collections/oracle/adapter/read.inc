                        let read = collections.reads.contains(span);
                        return match format_ffi::ct_resolve_name(5, u32::from(read), name.as_bytes()).unwrap() {
                            10 => Ok(Ty::List(Box::new(Ty::Record(decl.shape.clone())))),
                            11 => Err(collections::window_error(name, *span)),
                            _ => unreachable!(),
                        };
