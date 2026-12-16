"""Check provider calls during the original refused-delta test only.

A request number distinguishes different banks using the same export.
Install switches only after the normal package comparison, in scratch.
"""
import json
import os
import subprocess

BANKS = {
    "ah_index_reset": (1, 2, 3, 4, 5, 6, 8),
    "ah_live_reset": (7, 10, 11, 12, 13, 16),
    "ah_face_reset": (9,),
    "ah_dialogs_clear_cache": (13,),
    "ah_buffer_begin": (13,),
    "ah_scope_store": (14,),
    "ah_accent_reset": (15,),
    "ah_path_reset": (17,),
}


def instrument(bindings):
    for entry in BANKS:
        start = bindings.index("{", bindings.index("pub fn "+entry+"(")) + 1
        end = bindings.index("Ok(out_ret)", start)
        assert "laser_"+entry+"(" in bindings[start:end]
        # All these calls return success in this fixture. The modal
        # reset retires both the hidden set and the cached byte loan.
        good, bad = ("1", "0") if entry == "ah_scope_store" else ("true", "false")
        before = f"""
    let target = crate::flight::RESET_ID.with(|id| id.get());
    let selected = target != 0 &&
        std::env::var("AH_BANK").ok() == Some(format!("{{target}}/{entry}"));
    if selected {{
        eprintln!("flight reset {{target}}/{entry}");
        if std::env::var_os("AH_SKIP_RESET").is_some() {{ return Ok({bad}); }}
    }}
"""
        after = f"""
    if selected {{
        assert_eq!(out_ret, {good});
        out_ret = {bad};
        if std::env::var_os("AH_RUST_RESET").is_some() {{ return Ok({good}); }}
    }}
    """
        bindings = bindings[:start]+before+bindings[start:end]+after+bindings[end:]
    return bindings


def check(c, tree, work, cargo, env):
    flight = tree/"android/hybrid/src/flight.rs"
    switch = work/"abi/switch.rs"
    old = flight.read_text()
    bindings = switch.read_text()
    begin = "match request {"
    end = "_ => unreachable!(),\n            }"
    assert old.count(begin) == old.count(end) == 1
    draft = old.replace(begin, "RESET_ID.with(|id| id.set(*request));"+begin)
    draft = draft.replace(end, end+"\nRESET_ID.with(|id| id.set(0));")
    draft += "\nthread_local! {pub(crate) static RESET_ID: std::cell::Cell<u8> = std::cell::Cell::new(0);}\n"
    try:
        flight.write_text(draft)
        switch.write_text(instrument(bindings))
        built = c.run([*cargo,"--test","flight_1247","--no-run","--message-format=json"],tree,env=env)
        exe, = [x["executable"] for x in map(json.loads,built.splitlines())
                if x.get("executable") and x["target"]["name"]=="flight_1247"]
        args = [exe,"refused_delta_resets_encoder_and_recovers_whole_snapshot","--exact","--nocapture"]

        def trial(name, fail, **flags):
            p = subprocess.run(args, cwd=tree, env=dict(env,**flags), text=True,
                               stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=60)
            (work/("reset-"+name+".log")).write_text(p.stdout)
            if flags:
                assert "flight reset "+flags["AH_BANK"]+"\n" in p.stdout, (flags,p.stdout[-800:])
            assert p.returncode == (101 if fail else 0), (name,p.stdout[-800:])
            assert ("1 failed" if fail else "1 passed") in p.stdout, p.stdout[-800:]

        trial("control",False)
        checked = []
        for entry, ids in BANKS.items():
            for number in ids:
                key = str(number)+"/"+entry
                label = key.replace("/","-")
                trial(label+"-skip",True,AH_BANK=key,AH_SKIP_RESET="1")
                trial(label+"-changed",True,AH_BANK=key)
                # A substituted Rust success masks the wrong result.
                # The requirement that perturbation fails detects it.
                trial(label+"-replaced",False,AH_BANK=key,AH_RUST_RESET="1")
                checked.append(key)
        assert {n for numbers in BANKS.values() for n in numbers} == set(range(1,18))
        return dict(requests=17, skips_refused=len(checked), replacements_refused=len(checked),
                    calls=checked)
    finally:
        flight.write_text(old)
        switch.write_text(bindings)
