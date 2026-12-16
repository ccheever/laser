"""Generate test-only bypasses in scratch bindings, never in the K program."""
from pathlib import Path
import re


def fault(src):
    # A default result on the Rust side skips every generated entry.
    pattern=r'^( *pub fn (?:r#)?((?:reg_|roster_|surface_match|surface_save|save_failure|failure_kind|store_stamps|load_stamps|ce_|cl_|canvas_index|cp_surface_resource_reads)\w*|remember|restore|count|acknowledgement|append|discard|extent|read_part|set_gradients|get_gradients|describe|register|lookup|bind|issue|settle|inspect|drain)\(.*?\) -> Result<.*?, (?:LaserError|Error)> \{)$'
    def insert(match):
        name=match[2]
        return match[1]+f"""
        if let Ok(omit)=std::env::var("CE_DRAW_SKIP") {{
            if omit=="1" || omit=="{name}" {{ return Ok(Default::default()) }}
        }}
        if std::env::var_os("CE_REQUIRE_TRACE").is_some() {{eprintln!("DRAW_CALL {name}");}}"""
    text,count=re.subn(pattern,insert,src,flags=re.M)
    assert count>0
    return text


# Scratch bindings only. State-changing commands have no returned payload.
# Change the state they install, preserving a successful call and its status.
requests={
    "register": 'let empty; let arg_pool=if alter=="register" { empty=vec![0u8;arg_pool.len()]; &empty[..] } else {arg_pool};',
    "bind": 'let arg_names=if alter=="bind" { &[][..] } else {arg_names};',
    "issue": 'let arg_target=if alter=="issue" {0} else {arg_target};',
    "settle": 'let arg_ticket=if alter=="settle" {!arg_ticket} else {arg_ticket};',
}
responses={
    "inspect": 'match alter { "stamp"=>arg_result[0]^=1, "block"=>arg_result[1]^=1, "reads"=>arg_result[2]^=1, _=>() }',
    "lookup": 'if alter=="lookup" { value=0; }',
    "drain": 'if alter=="drain" && !arg_dst.is_empty() {arg_dst[0]=0;}',
    "ce_requires_draws": 'if alter=="ce_requires_draws" {out_ret=false;}',
    "cp_surface_resource_reads": 'if alter=="cp_surface_resource_reads" {dst[0]=0;}',
}


def alterations(src):
    # Mutate only after the generated method has checked the ABI status.
    for name in [*requests,*responses]:
        pattern=r'^( *pub fn (?:r#)?'+name+r'\(.*?\) -> Result<.*?, (?:LaserError|Error)> \{)$'
        m=re.search(pattern,src,re.M)
        if not m: continue
        end=src.index("\n"+m[1].split("pub fn")[0]+"}",m.end())
        lines=src[m.end():end].splitlines()
        lines.insert(1,'''        static MODE: std::sync::OnceLock<String>=std::sync::OnceLock::new();
        let alter=MODE.get_or_init(||std::env::var("CE_DRAW_ALTER").unwrap_or_default()).as_str();''')
        if name in requests:
            lines.insert(2,"        "+requests[name])
        else:
            assert lines[-2].endswith("?;"),(name,lines[-2])
            lines.insert(-1,"        "+responses[name])
        src=src[:m.end()]+"\n".join(lines)+src[end:]
    return src


def shadow(source, entry):
    """Replace one result with a Rust answer after the live K call."""
    def edit(old,new):
        nonlocal source
        assert source.count(old)==1,old
        source=source.replace(old,new)

    if entry in ("register","lookup"):
        # A stock map uses strings. Compute its equivalent one-based
        # handles independently in this scratch-only copy of NamePages.
        edit("pages: Vec<RefCell<Session>>,","pages: Vec<RefCell<Session>>, rust:Vec<Vec<u8>>,")
        edit("let mut pages = Vec::new();","let mut pages = Vec::new(); let mut rust=Vec::new();")
        edit("for word in words {","for word in words { rust.push(word.to_vec());")
        edit("flush(&bytes, &ends);\n        Self {","flush(&bytes, &ends); rust.sort(); rust.dedup();\n        Self { rust,")
        edit("u32::try_from(prior).unwrap()","self.rust.binary_search_by(|s|s.as_slice().cmp(word)).map_or(0,|i|i as u32+1)")
        return source

    # For void methods the answer is the updated ledger. Keep an
    # independent pinned ledger for the observable state in this mutant.
    edit("names: NamePages,","names: NamePages, rust:super::original::Resources,")
    edit("names: NamePages::with_width(plan, width),","names: NamePages::with_width(plan, width), rust:super::original::Resources::new(plan,drawers),")
    edit("let rank = self.id(target);","self.rust.issued(ticket,target); let rank = self.id(target);")
    edit("self.names.pages[0].get_mut().settle(0, ticket).unwrap();",
         "self.names.pages[0].get_mut().settle(0, ticket).unwrap(); self.rust.settled(ticket);")
    if entry!="drain":
        edit("let rank = self.id(drawer);",
             "let rank = self.id(drawer); self.rust.seed_bypass=flags.1; self.rust.seed_resource_reads=flags.0;")
        # The existing method borrows self immutably. Only the scratch
        # stream needs this mutable loan to pass the stock test flags.
        edit("fn status(&self,","fn status(&mut self,")
        edit("self.reads.set(result[2]);", "let (stamp,block)=self.rust.status(drawer); self.reads.set(self.rust.reads.get() as u64);")
        edit("(result[0], result[1] as u32)", "(stamp,block.map_or(0,|s|self.id(s)))")
    if entry!="inspect":
        edit("\n        dst\n","\n        std::mem::take(&mut self.rust.ready).iter().map(|s|self.id(s)).collect()\n")
    return source
