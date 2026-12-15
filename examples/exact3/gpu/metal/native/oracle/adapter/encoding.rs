impl EncoderScope<'_> {
    pub fn open<E: ?Sized + 'static>(&self, encoder: Obj<E>) -> Encoding<'_, E>
    where
        ProtocolObject<E>: MTLCommandEncoder,
    {
        Encoding {
            encoder: Some(encoder),
            scope: self,
            state: {
                let mut state = gm_owners::GmEncoding::default();
                // Local slots one and two hold the command buffer and encoder.
                gm_owners::gm_scope_open(&mut state, 1, 2, 0).unwrap();
                state
            },
        }
    }
}

pub(super) struct Encoding<'a, E: ?Sized + 'static>
where
    ProtocolObject<E>: MTLCommandEncoder,
{
    encoder: Option<Obj<E>>,
    scope: &'a EncoderScope<'a>,
    state: gm_owners::GmEncoding,
}

impl<E: ?Sized + 'static> Encoding<'_, E>
where
    ProtocolObject<E>: MTLCommandEncoder,
{
    pub fn end(mut self) {
        gm_owners::gm_scope_event(&mut self.state, 0).unwrap();
        assert_eq!(self.state.failed, 2);
        self.endEncoding();
        gm_owners::gm_scope_event(&mut self.state, 2).unwrap();
        assert_eq!(self.state.failed, 0);
        self.encoder = None;
    }
}

impl<E: ?Sized + 'static> std::ops::Deref for Encoding<'_, E>
where
    ProtocolObject<E>: MTLCommandEncoder,
{
    type Target = ProtocolObject<E>;
    fn deref(&self) -> &Self::Target {
        self.encoder.as_deref().expect("open encoder")
    }
}

impl<E: ?Sized + 'static> Drop for Encoding<'_, E>
where
    ProtocolObject<E>: MTLCommandEncoder,
{
    fn drop(&mut self) {
        let Some(encoder) = self.encoder.take() else {
            return;
        };
        gm_owners::gm_scope_event(&mut self.state, 1).unwrap();
        loop {
            let operation = match self.state.failed {
                0 => return,
                3 | 4 => "close refused encoder",
                5 => "retry encoder close",
                6 => {
                    self.scope.cleanup.set(Some(FailedEncoding {
                        owners: Some((
                            ProtocolObject::from_retained(encoder),
                            self.scope.cmd.clone(),
                        )),
                        state: self.state,
                    }));
                    return;
                }
                _ => unreachable!("invalid encoder request"),
            };
            let result = native(operation, || encoder.endEncoding());
            gm_owners::gm_scope_event(&mut self.state, 2 + u32::from(result.is_err())).unwrap();
        }
    }
}

type EncodingOwners = (Obj<dyn MTLCommandEncoder>, Obj<dyn MTLCommandBuffer>);

pub(super) struct FailedEncoding {
    owners: Option<EncodingOwners>,
    state: gm_owners::GmEncoding,
}

impl FailedEncoding {
    fn finish(&mut self, event: u32) -> Result<(), String> {
        let Some((encoder, _)) = &self.owners else {
            return Ok(());
        };
        gm_owners::gm_scope_event(&mut self.state, event).unwrap();
        assert!(matches!(self.state.failed, 7 | 8));
        let result = native("close faulted encoder", || encoder.endEncoding());
        gm_owners::gm_scope_event(&mut self.state, 2 + u32::from(result.is_err())).unwrap();
        match self.state.failed {
            0 => self.owners = None,
            6 => {}
            9 => std::mem::forget(self.owners.take()),
            _ => unreachable!("invalid recovery request"),
        }
        result
    }

    pub fn close(&mut self) -> Result<(), String> {
        self.finish(4)
    }
}

impl Drop for FailedEncoding {
    fn drop(&mut self) {
        let _ = self.finish(5);
    }
}
