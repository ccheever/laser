"""Link only the generated K library, in a private copy of the Cargo workspace."""
from pathlib import Path
import hashlib
from .witness import entries, instrument
import shutil


def bindings(tree, dest):
    package = tree/"session/resident_k"
    package.mkdir()
    (package/"Cargo.toml").write_text("""[package]
name = "resident_k"
version = "0.1.0"
edition = "2021"
[lib]
path = "lib.rs"
""")
    archive = dest/"libresident.a"
    name = "resident_" + hashlib.sha256(archive.read_bytes()).hexdigest()
    shutil.copyfile(archive, package/("lib"+name+".a"))
    owner = dest/"libtickets.a"
    owner_name = "tickets_" + hashlib.sha256(owner.read_bytes()).hexdigest()
    shutil.copyfile(owner, package/("lib"+owner_name+".a"))
    controls = dest/"libcontrols.a"
    control_name = "controls_" + hashlib.sha256(controls.read_bytes()).hexdigest()
    shutil.copyfile(controls, package/("lib"+control_name+".a"))
    shutil.copyfile(dest/"controls.rs", package/"controls.rs")
    hits = dest/"hits"
    if hits.exists():
        shutil.rmtree(hits)
    hits.mkdir()
    (package/"tickets.rs").write_text(instrument((dest/"tickets.rs").read_text(), hits))
    (package/"lib.rs").write_text(Path("oracle/adapter/fault.rs").read_text() +
        instrument((dest/"resident.rs").read_text(), hits) +
        '\npub mod controls { include!("controls.rs"); }\n' +
        '\npub mod tickets { include!("tickets.rs"); }\n')
    (package/"build.rs").write_text('''fn main() {
    println!("cargo:rustc-link-search=native={}", std::env::var("CARGO_MANIFEST_DIR").unwrap());
    println!("cargo:rustc-link-lib=static=ARCHIVE");
    println!("cargo:rustc-link-lib=static=OWNER");
    println!("cargo:rustc-link-lib=static=CONTROLS");
    println!("cargo:rerun-if-changed=libCONTROLS.a");
    println!("cargo:rerun-if-changed=libOWNER.a");
    println!("cargo:rerun-if-changed=libARCHIVE.a");
}
'''.replace("ARCHIVE", name).replace("OWNER", owner_name).replace("CONTROLS", control_name))
    manifest = tree/"session/Cargo.toml"
    manifest.write_text(manifest.read_text().replace("[dependencies]\n",
        '[dependencies]\nresident_k = {path = "resident_k"}\n', 1))
    lock = tree/"Cargo.lock"
    s = lock.read_text()
    at = s.index("dependencies = [", s.index('name = "exact-session"')) + len("dependencies = [")
    lock.write_text(s[:at]+'\n "resident_k",'+s[at:]+
                    '\n[[package]]\nname = "resident_k"\nversion = "0.1.0"\n')


def replace(s, old, new):
    assert s.count(old) == 1, old
    return s.replace(old, new)


def overlay(s):
    start = s.index("        let site = u32::try_from(site)")
    end = s.index("\n    }", start)
    s = s[:start] + '''        let row = resident_k::ses_resident_mount(site, use_id.is_some(), use_id.unwrap_or(0), 1).unwrap();
        assert_ne!(row.keys, 0, "a mounted node must fit the plan");
        Self { address: row.address, keys }''' + s[end:]
    s = replace(s, "site: self.address >> 32,", "site: resident_k::ses_resident_site(self.address).unwrap(),")
    s = replace(s, "(self.address as u32).checked_sub(1)",
                "u32::try_from(resident_k::ses_resident_use(self.address).unwrap()).ok()")
    s = replace(s, "crate::digest(prefix, input.as_bytes())",
                "resident_k::ses_resident_digest(prefix, input.as_bytes()).unwrap()")
    src = Path("oracle/adapter")
    s = s[:s.index("fn delta(")] + (src/"adapter-extra.rs").read_text() + (src/"mounts.rs").read_text() + s[s.index("impl MountKey {"):]
    counts = s[s.index("    #[cfg(test)]\n    fn count_authorization"):s.index("    fn offer_current")]
    s = s[:s.index("    fn authorize(")] + counts + (src/"authorize.rs").read_text() + s[s.index("    fn take_work("):]
    s = replace(s, "seen.method == CALL", "resident_k::ses_resident_is_call(seen.method.as_bytes()).unwrap()")
    s = replace(s, "if self.seen.presented == self.seen.engine {",
                "if resident_k::ses_resident_may_drain(self.seen.engine, self.seen.presented).unwrap() {")
    start = s.index("                return crate::condition::presented(")
    end = s.index("\n            }", start)
    s = s[:start] + """                let mut text = [0; 256];
                let result = resident_k::ses_holds(self.seen.engine, self.seen.presented,
                    wanted.is_some(), wanted.unwrap_or(0), &mut text).unwrap();
                let message = String::from_utf8(text[..result as u32 as usize].to_vec()).unwrap();
                return match result >> 32 { 0 => Ok(message), 5 => Err(message), _ => unreachable!() };""" + s[end:]
    start = s.index("            let valid = |v: &Viewport|")
    end = s.index("            let resized", start)
    s = s[:start] + """            let valid = |v: &Viewport| resident_k::ses_resident_viewport(
                v.width.to_bits(), v.height.to_bits(), v.font.to_bits()).unwrap();
""" + s[end:]
    s = replace(s, "if std::fs::read(path).ok().as_ref() != Some(written) {",
                """let bytes = std::fs::read(path);
            if !resident_k::ses_resident_file_check(true, true, bytes.is_ok(), written,
                bytes.as_deref().unwrap_or_default()).unwrap() {""")
    start = s.index("    pub fn called(")
    end = s.index("    /// Deliver what the partition", start)
    s = s[:start] + (src/"calls.rs").read_text() + s[end:]
    start = s.index("            let settled = match delivered")
    end = s.index("            api::Called {", start)
    s = s[:start] + (src/"settlement.rs").read_text() + s[end:]
    start = s.index("        let asked = asked.filter(|t|")
    end = s.index("                Some(Asked {", start)
    s = s[:start] + """        asked.filter_map(|ticket| {
                let (_, seen) = self.books.held.get(&ticket)?;
                let action = resident_k::ses_resident_dispatch(self.books.outstanding.contains(&ticket),
                    self.dispatched_calls.contains(&ticket), self.saved_calls.contains_key(&ticket)).unwrap();
                match action {
                    0 => return None,
                    1 => { self.dispatched_calls.insert(ticket); }
                    2 => (),
                    _ => unreachable!(),
                }
                let saved = self.saved_calls.remove(&ticket);
""" + s[end:]
    s = replace(s, "fn digest(&self, prefix: u64) -> u64", "fn resident_input(&self) -> String")
    s = replace(s, "resident_k::ses_resident_digest(prefix, input.as_bytes()).unwrap()", "input")
    s = replace(s, 'crate::digest(0, b"")', 'resident_k::ses_resident_digest(0, b"").unwrap()')
    s = s[:s.index("            let unchanged = refused")] + s[s.index("            let entry = match turn.cause"):]
    s = s[:s.index("            let (moved, at) = self.digests")] + (src/"advance.rs").read_text() + s[s.index("            self.journal.push(entry);"):]
    s = s[:s.index("    fn checkpoint_parts(")] + (src/"points.rs").read_text() + s[s.index("    fn boards("):]
    s = s[:s.index("    fn located_selection(")] + (src/"locate.rs").read_text() + s[s.index("    /// Replay to turn"):]
    s = replace(s, "let queued = posted == Verdict::Queued;", "let queued = resident_k::ses_resident_run_input(posted as u32).unwrap();")
    s = s[:s.index("        let retain = |op: &Op|")] + """        let retain = |op: &Op| {
            let tag = match op { Acknowledge(_) => 19, Refuse(_) => 20, TakeRevision => 17,
                Op::Sync(_) => 8, _ => unreachable!() };
            resident_k::ses_resident_retain(tag, edit, edited,
                matches!(answer, Answer::Verdict(Verdict::Accepted))).unwrap()
        };
""" + s[s.index("        if let Some(op) = host.filter(retain)"):]
    start = s.index("        for (_, path, _, _, at) in &files {")
    end = s.index("    }\n    pub(super) fn check_saved_design", start)
    s = s[:start] + (src/"restore.rs").read_text() + s[end:]
    start = s.index("                    let admitted_observation = matches!(event, Event::Observed")
    end = s.index("                    engine.replay_event", start)
    s = s[:start] + """                    let verdict = original_turns.get(i).map_or(u32::MAX, |turn| turn.verdict as u32);
                    let admitted_observation = resident_k::ses_resident_replay_action(
                        1, verdict, matches!(event, Event::Observed { .. }), false, false).unwrap() == 2;
""" + s[end:]
    start = s.index("                return match (", s.index("            Until::Settled(ticket) =>"))
    end = s.index("            }\n            Until::Shows",start)
    s = s[:start] + """                let mut text = [0;64];
                let result = resident_k::ses_resident_settled(*ticket, self.books.outstanding.contains(ticket),
                    self.books.held.contains_key(ticket), &mut text).unwrap();
                let message = String::from_utf8(text[..result as u32 as usize].to_vec()).unwrap();
                return match result >> 32 { 0 => Ok(message), 5 => Err(message), _ => unreachable!() };
""" + s[end:]
    s = replace(s, 'if property == "row_gap" {', 'if resident_k::ses_resident_needs_layout(property.as_bytes()).unwrap() {')
    start = s.index("        let node = target", s.index("    fn style_trace("))
    end = s.index("            .or_else(|| record::shown_node", start)
    s = s[:start] + """        let node = u32::try_from(resident_k::ses_resident_selector(target.as_bytes()).unwrap()).ok()
""" + s[end:]
    s = s.replace("std::collections::BTreeSet<MountKey>", "Vec<MountKey>").replace("BTreeSet<MountKey>", "Vec<MountKey>")
    s = replace(s, "shown: Default::default()", "shown: Vec::new()")
    s = replace(s, "Vec::with_capacity(n), BTreeSet::new()", "Vec::with_capacity(n), Vec::new()")
    s = replace(s, "digests: Vec<(u64, u64)>", "digests: Vec<resident_k::SesCheckpoint>")
    s = replace(s, 'vec![(0, resident_k::ses_resident_digest(0, b"").unwrap())]',
                'vec![resident_k::SesCheckpoint {turns: 0, digest: resident_k::ses_resident_digest(0, b"").unwrap()}]')
    s = replace(s, "if std::fs::read(&path).ok().as_ref() != Some(&written) {",
                """let bytes = std::fs::read(&path);
            let file = resident_k::SesResidentFile {path: 1, opened: 1, written: 1, external: 0};
            if resident_k::ses_resident_preimage(file, true, bytes.is_ok(), &written, bytes.as_deref().unwrap_or_default()).unwrap() != 0 {""")
    from .registry import register
    return register(storage(s, src), src, replace)


def install(tree, dest):
    bindings(tree, dest)
    module = tree/"session/src/state.rs"
    src = overlay(module.read_text())
    module.write_text(src)
    return entries(src)


def storage(s, src):
    s = replace(s, "use std::collections::{BTreeMap, BTreeSet};", "#[cfg(test)]\nuse std::collections::BTreeMap;")
    # The test-only BTreeMap which deliberately merges two calls stays in Rust.
    for old, new in [
        ("held: BTreeMap<Ticket, (C, Seen)>", "held: ResidentPayloads<(C, Seen)>"),
        ("let (held, outstanding) = (BTreeMap::new(), BTreeSet::new());",
         "let (held, outstanding) = (ResidentPayloads::default(), ResidentIndex::default());"),
        ("saved_calls: BTreeMap<Ticket, Reply>", "saved_calls: ResidentPayloads<Reply>"),
        ("saved_calls: BTreeMap::new()", "saved_calls: ResidentPayloads::default()"),
        ("let seen = |t| self.held[t].1.clone();", "let seen = |t| self.held[&t].1.clone();"),
        ("self.books.outstanding.iter().any(|t| self.books.is_call(t))",
         "self.books.outstanding.iter().any(|t| self.books.is_call(&t))"),
        ("offers.into_iter().filter_map", "offers.iter().filter_map"),
        ("for (t, (_, seen)) in &mut books.held {",
         """for ticket in books.held.index.keys() {
            let t = &ticket;
            let (_, seen) = books.held.get_mut(t).unwrap();"""),
        ("let (work, cancelled) = (vec![], vec![]);",
         "let (work, cancelled) = (vec![], ResidentQueue::default());"),
        ("cancelled: Vec<Ticket>", "cancelled: ResidentQueue"),
        ("asked: Vec<Ticket>", "asked: ResidentQueue"),
        ("asked: vec![]", "asked: ResidentQueue::default()"),
        ("std::mem::take(&mut self.cancelled)", "self.cancelled.drain()"),
        ("std::mem::take(&mut self.asked)", "self.asked.drain()"),
        ("self.cancelled.extend(cancelled);", "self.cancelled.append(&cancelled);"),
        ("self.asked.extend(calls);", "self.asked.append(&calls);"),
        ("(self.books.outstanding(), vec![])", "(self.books.outstanding(), ResidentQueue::default())"),
        ("self.asked = calls.copied().collect();", "self.asked = ResidentQueue::default();\n            self.asked.append(&calls.copied().collect::<Vec<_>>());"),
    ]:
        s = replace(s, old, new)
    for name in ("outstanding", "retired", "legacy_reoffered", "legacy_offers", "dispatched_calls"):
        s = replace(s, name+": BTreeSet<Ticket>", name+": ResidentIndex")
        if name != "outstanding":
            s = replace(s, name+": BTreeSet::new()", name+": ResidentIndex::default()")
    start = s.index("        self.legacy_reoffered\n")
    end = s.index("        for entry in &self.journal[n..]", start)
    s = s[:start] + """        let retained = books.held.index.keys();
        self.legacy_reoffered.retain_keys(&retained);
        self.legacy_offers.clear();
        self.saved_calls.retain_keys(&retained);
        self.dispatched_calls.retain_keys(&retained);
""" + s[end:]
    start = s.index("        self.dispatched_calls\n", s.index("        let retained = books.held.index.keys();"))
    end = s.index("        if let Some(board) = board",start)
    s = s[:start] + """        let asks = books.outstanding.iter().filter(|t| {
            resident_k::ses_resident_dispatch(books.is_call(t), self.dispatched_calls.contains(t),
                self.saved_calls.contains_key(t)).unwrap() != 0
        }).collect::<Vec<_>>();
        self.asked = ResidentQueue::default();
        self.asked.append(&asks);
""" + s[end:]
    return s + "\n" + (src/"index.rs").read_text()
