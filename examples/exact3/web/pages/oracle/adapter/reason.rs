// Keep the enum expected by the engine and the unmodified unit tests.
// K owns the schema and emits the complete tagged JSON object.
impl Reason {
    pub(super) fn wire(&self, chunk: usize) -> Vec<u8> {
        let mut loc = None;
        let mut node = 0;
        let mut second = "";
        let (tag, choice, first): (u32, bool, &str) = match self {
            Self::Resource { resource } => (0, false, resource),
            Self::Mutation { mutation } => (1, false, mutation),
            Self::Slot { slot, why } => (2, *why == SlotReason::Persist, slot),
            Self::Timer { task } => (3, task.is_some(), task.as_deref().unwrap_or_default()),
            Self::PendingRequest { resource } => (
                4,
                resource.is_some(),
                resource.as_deref().unwrap_or_default(),
            ),
            Self::StateBinding { location, slot } => {
                loc = Some(location);
                (5, false, slot)
            }
            Self::UrlInputBinding { location, input } => {
                loc = Some(location);
                (6, false, input)
            }
            Self::Handler { location, action } => {
                loc = Some(location);
                (7, false, action)
            }
            Self::LinkEffect { target, effect } => (8, *effect == LinkEffect::Command, target),
            Self::LinkSlotWrite { target, slot } => {
                second = slot;
                (9, false, target)
            }
            Self::LinkFailed { target } => (10, false, target),
            Self::BootFailed => (11, false, ""),
            Self::UnmappedNode => (12, false, ""),
            Self::MissingOwner { node: id } => {
                node = *id;
                (13, false, "")
            }
            Self::Unproved { why } => (14, false, why),
            Self::Settled { code } => {
                node = *code;
                (15, false, "")
            }
        };
        let file = loc.and_then(|x| x.file.as_deref());
        let line = loc.and_then(|x| x.line);
        let column = loc.and_then(|x| x.column);
        let flags = u32::from(choice)
            | (u32::from(file.is_some()) << 1)
            | (u32::from(line.is_some()) << 2)
            | (u32::from(column.is_some()) << 3);
        let fields = [first, second, file.unwrap_or_default()];
        let wide = fields.iter().any(|x| x.len() > chunk);
        // For a packet larger than one ABI slice, ask K for the skeleton.
        // K quotes UTF-8 fragments separately. No input text enters the
        // skeleton, so the three one-byte markers cannot collide with it.
        let [a, b, c] = if wide { ["A", "B", "C"] } else { fields };
        let mut buffer = vec![0; 256 + 6 * (a.len() + b.len() + c.len())];
        let size = k::web_pages_reason_json(
            tag,
            flags,
            loc.map_or(node, |x| x.node),
            line.unwrap_or_default(),
            column.unwrap_or_default(),
            a.as_bytes(),
            b.as_bytes(),
            c.as_bytes(),
            &mut buffer,
        )
        .unwrap();
        buffer.truncate(usize::try_from(size).unwrap());
        if !wide {
            return buffer;
        }
        let mut output = Vec::new();
        for &byte in &buffer {
            if !(b'A'..=b'C').contains(&byte) {
                output.push(byte);
                continue;
            }
            let mut rest = fields[(byte - b'A') as usize];
            while !rest.is_empty() {
                let end = rest.floor_char_boundary(chunk.min(rest.len()));
                let mut piece = vec![0; 6 * end + 2];
                let n = k::web_pages_reason_json(
                    16,
                    0,
                    0,
                    0,
                    0,
                    rest[..end].as_bytes(),
                    b"",
                    b"",
                    &mut piece,
                )
                .unwrap();
                output.extend_from_slice(&piece[1..usize::try_from(n).unwrap() - 1]);
                rest = &rest[end..];
            }
        }
        output
    }
}

// build_entry consumes a serde_json::Value. This conversion is the typed
// host boundary. No reason fields or omissions are selected here.
impl Serialize for Reason {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let bytes = self.wire(16 << 20);
        let value: serde_json::Value =
            serde_json::from_slice(&bytes).map_err(serde::ser::Error::custom)?;
        value.serialize(serializer)
    }
}
