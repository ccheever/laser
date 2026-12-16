"""Keep typed provider loans while K selects the installed state layout."""
from pathlib import Path
import shutil


def install_state(state, directory, replace):
    shutil.copyfile(Path(__file__).with_name("state_bridge.rs"), state.parent / "state_bridge.rs")
    replace(state, "#[derive(Default)]\nstruct MountedState<const SELECT: u32>", "pub struct Session<",
            'include!("state_bridge.rs");\n\n')
    font = directory / "root_font.rs"
    replace(font, "        if SELECT & crate::ROOT_FONT == 0 {\n            return None;", "\n    }",
            """        let (3, MountedState::Extended(pair)) = (self.state.loan(), &self.state) else {
            return None;
        };
        Some(pair.1.as_ref()?.preference())""")
    replace(font, "        if SELECT & crate::STATEFUL == 0 {", "    pub(super) fn effective(",
            """        match (self.loan(), self) {
            (1, Self::Plain(value)) => Some((value.as_mut(), None)),
            (2, Self::Extended(pair)) => Some((&mut pair.0, None)),
            (3, Self::Extended(pair)) => Some((&mut pair.0, pair.1.as_mut())),
            (0, _) => None,
            _ => panic!("missing selected state loan"),
        }
    }

""")
    replace(directory / "mount.rs", "    session.state = if const { SELECT & crate::ROOT_FONT != 0 } {",
            "    session.mounted = mounted;",
            """    let command = SELECT & crate::ROOT_FONT != 0 && crate::sets_root_font(used);
    #[cfg(test)]
    if std::env::var("CP_STATE_FAULT").as_deref() == Ok("skip") {
        return Err("skipped state layout".into());
    }
    let layout = super::port::native::ffi::cp_session_state_layout(SELECT, command).unwrap();
    #[cfg(test)]
    let layout = if std::env::var("CP_STATE_FAULT").as_deref() == Ok("reply") { 0 } else { layout };
    session.state = match layout {
        1 => MountedState::Plain(Box::new(state)),
        2 | 3 => {
            let forward = links.property_mask & crate::CONTROLS != 0;
            let font = (layout == 3)
                .then(|| root_font::RootFont::new(p, order, core.body_font(), forward, session.port.clone()));
            MountedState::Extended(Box::new((state, font)))
        }
        _ => return Err("invalid mounted state layout".into()),
    };
""")
