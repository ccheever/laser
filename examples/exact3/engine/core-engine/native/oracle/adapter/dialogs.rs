#[path = "ce_packet.rs"]
pub(super) mod packet;

impl Dialogs {
    pub fn publish(
        &self,
        tables: &mut exact_scene::Tables,
        links: Option<NativeTables>,
        numbers: &NodeNumbers,
        rows: &PublishedRows,
        reader: &ReaderProjection,
    ) -> Result<(), String> {
        #[cfg(test)]
        assert!(!self.refuse_rebuild, "rebuilt unrelated dialogs");
        let p = packet::Packet::dialogs(self, tables, links, numbers, rows, reader);
        p.check()?;
        let mut dst = vec![0; p.words.len()];
        let mut stack = vec![0; p.words.len() / 16];
        let mode = if cfg!(exact_host_appkit) {
            0
        } else if UIKIT_BAR_MENUS {
            1
        } else {
            2
        };
        tables.sides.dialogs.clear();
        tables.sides.dialogparts.clear();
        tables.sides.invocations.clear();
        tables.sides.context_menus.clear();
        let status = ce_native_abi::ce_native_dialog_publish(
            &p.words, &p.edges, &p.pool, mode, &mut stack, &mut dst,
        )
        .map_err(|e| format!("{e:?}"))?;
        let arg = (status >> 32) as u32;
        match status as u32 {
            0=>(),
            5=>return Err(POPOVER_ERR.into()),
            6=>return Err(format!("dialog node {arg} has no matching published row")),
            7=>return Err(format!("command `{}` has no native presentation; use show-modal, close, request-close or a popover command",p.read(arg))),
            8=>return Err(format!("commandfor `{}` has no target; give the dialog or popover that id",p.read(arg))),
            9=>return Err(format!("alertPart `{}` is unknown; use the compiler's alert parts",p.read(arg))),
            _=>return Err(format!("native projection refused {status}"))
        }
        let s = &mut tables.sides;
        for (&node, &i) in &p.ids {
            let a = &dst[i as usize..];
            if a[0] != 0 {
                side(s, exact_scene::ContextMenu::new(node, a[0]));
            }
            if a[2] != 0 {
                side(s, exact_scene::Invocation::new(node, a[1], a[2]));
            }
            if a[4] != 0 {
                side(s, exact_scene::DialogPart::new(node, a[3], a[4], a[5]));
            }
            if a[6] != 0 {
                insert(
                    s,
                    exact_scene::Dialog::new(node, a[6] - 1, a[7], a[8], a[9], a[10]),
                    p.read(a[11]).to_owned(),
                );
            }
        }
        Ok(())
    }
}
