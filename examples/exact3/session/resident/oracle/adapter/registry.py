"""Place the registry boundary around the original replay and host effects."""
from textwrap import indent


def register(s, src, replace):
    s = replace(s, "    pub(super) engine: E,", """    pub(super) engine: E,
    engines: resident_k::SesResidentEngines,""")
    s = replace(s, "        let (journal, books) = (vec![], Books::new());", """        // A host registration is private to one State, including unnamed sessions.
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        let id = NEXT.try_update(std::sync::atomic::Ordering::Relaxed,
            std::sync::atomic::Ordering::Relaxed, |n| n.checked_add(1)).unwrap();
        let engines = resident_k::ses_resident_engines(id).unwrap();
        assert_eq!(engines.registry.session, id);
        let (journal, books) = (vec![], Books::new());""")
    s = replace(s, "            engine,\n            state_schema: None,",
                "            engine,\n            engines,\n            state_schema: None,")
    assert s.count("self.engine.post(event)") == 2
    s = s.replace("self.engine.post(event)", "self.registered_post(event)")
    start = s.index("        let (mut fresh, mut books, mut seen, mounts)")
    check = s.index("        let board = commit", start)
    suffix = s.index("        if let Some(checkpoint) = restore", check)
    s = (s[:start] + (src/"make.rs").read_text() + indent(s[check:suffix], "    ")
         + (src/"publish.rs").read_text() + s[suffix:])
    start = s.index("        let reset = fresh.finish_journal_replay();")
    end = s.index("        self.state_schema = None;", start)
    s = s[:start] + """        (self.engine, self.books) = (fresh, books);
        self.acknowledge_drop(&release);
        let actor = self.engines.actor;
        let seen = Revisions { engine: actor.seen.engine, presented: actor.seen.presented };
        let n = actor.state.journal as usize;
""" + s[end:]
    s = replace(s, """        if reset {
            self.between.push((n, Between::ResetPresentation));
        }""", """        if actor.state.between as usize > cursor {
            let marker = between[cursor].entry;
            assert_eq!(marker.tag, 2);
            self.between.push((marker.turn as usize, Between::ResetPresentation));
        }""")
    # Keep the engine and all released capabilities alive even if a
    # fallible step exits the replay loop before the comparison phase.
    start = s.index("    fn replay(\n")
    end = s.index("    pub(super) fn check_state_schema", start)
    body = s[start:end]
    body = replace(body, "    fn replay(\n        &self,", """    fn replay_into(
        &self,
        engine: &mut E,
        books: &mut Books<E::Capability>,""")
    body = replace(body, "(E, Books<E::Capability>, Revisions, Vec<Mounts>)", "(Revisions, Vec<Mounts>)")
    a = body.index("        #[cfg(test)]\n        if let Some(hook)")
    b = body.index("        if let Some(generation)",a)
    body = body[:a] + "        let mut seen = Revisions::default();\n" + body[b:]
    body = body.replace("books.take(&mut engine,", "books.take(engine,")
    body = replace(body, "Self::scene_of(&engine)", "Self::scene_of(engine)")
    body = replace(body, "Ok((engine, books, seen, mounts))", "Ok((seen, mounts))")
    return s[:start] + (src/"registry.rs").read_text() + body + s[end:]
