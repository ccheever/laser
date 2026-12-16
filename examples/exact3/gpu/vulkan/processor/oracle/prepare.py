"""Overlay only processor support in the scratch GPU workspace."""
from pathlib import Path

def support(original, harvest):
    start = original.index("let counted = [0, 1].map(|counter| {")
    end = original.index("        let spent =", start)
    inner = original[original.index("{", start)+1:original.index("});", start)]
    for name in ["from", "to"]:
        inner = inner.replace(name+".counted[counter]", name)
    extra = "fn original_delta(from: Option<[u64;3]>, to: Option<[u64;3]>) -> Option<[u64;3]> {" + inner + "}\n"
    source = original[:start] + """let counted = [0, 1].map(|counter|
            perf_delta(from.counted[counter], to.counted[counter]));
""" + original[end:]
    prefix = source.index("use std::time")
    macro = Path("oracle/adapter/observe.in").read_text()
    source = source[:prefix] + macro + source[prefix:]
    if harvest:
        source += extra + Path("oracle/edges.in").read_text() + Path("oracle/generated.in").read_text()
    source = records(columns(source, harvest), harvest)
    if not harvest:
        for key in ["fn spread(", "pub fn mean_khz("]:
            source = replace_body(source, key, "")
        source += Path("oracle/adapter/numeric.in").read_text()
    return source

def replace_body(source, key, new):
    start = source.index(key)
    left = source.index("{", start)
    spaces = source[source.rfind("\n", 0, start)+1:start]
    end = source.index("\n" + spaces + "}", left) + len(spaces) + 2
    # Remove the original item documentation with its implementation.
    start -= len(spaces)
    while start and source[:start].splitlines()[-1].lstrip().startswith("///"):
        start = source.rfind("\n", 0, start-1) + 1
    return source[:start] + new + source[end:]

def columns(source, harvest):
    keys = ["pub fn identities(", "pub fn ranked(", "fn exact(", "pub fn sampling_row("]
    for key in keys:
        if harvest:
            source = source.replace(key, key.replace("fn ", "fn original_"))
        else:
            source = replace_body(source, key, "")
    left = source.index("    let cycles = |of:")
    right = source.index(" else {", left)
    source = source[:left] + """    let (Some(ours), Some(reference)) = (cycle_column(read[0]), cycle_column(read[1]))""" + source[right:]
    source = source.replace("        exact(ours),","        ours,").replace("        exact(reference),","        reference,")
    if harvest:
        start = source.index("    let whole = |of:")
        end = source.index("    let cost = match", start)
        source += """
fn sampling_values(plain:&[Option<[u64;3]>], more:&[Option<[u64;3]>], times:u64, frames:u64) -> Option<[f64;3]> {
""" + source[start:end] + """
    let (plain, more) = (whole(plain)?, whole(more)?);
    let one = (more - plain) / times as f64;
    Some([one, plain, one / plain])
}
"""
    return source + Path("oracle/adapter/columns.in").read_text() + Path("oracle/adapter/topology.in").read_text()

def records(source, harvest):
    for key in ["pub fn busy(", "pub fn estimate("]:
        if harvest:
            source = source.replace(key, key.replace("fn ", "fn original_"))
        else:
            source = replace_body(source, key, "")
    if harvest:
        source = source.replace("pub fn summary(", "pub fn original_summary(")
        i = source.index("pub fn original_summary(")
        j = source.index("\n}",i)
        raw = source[i:j].replace("b.busy()", "b.original_busy()").replace("b.estimate()", "b.original_estimate()")
        source = source[:i]+raw+source[j:]+Path("oracle/summary.in").read_text()
    else:
        source = replace_body(source,"fn millions(", "")
        source = replace_body(source,"pub fn summary(", "")
        start = source.index("/// What a process said of itself:")
        end = source.index("/// Reads a record's rows", start)
        source = source[:start]+source[end:]
    source = source.replace("    let mut processes: Vec", "    #[cfg(harvest)]\n    let mut processes: Vec")
    start = source.index("    for line in record.lines()")
    end = source.index("    for (line, fields) in later")
    source = source[:start]+"""    let mut order = block_order(record).into_iter();
    let mut tape = Tape::new(frames);
    let parsed = (|| -> Result<(),String> {
""" + source[start:end] + """
    Ok(())
    })();
    tape.finish()?;
    parsed?;
""" + source[end:]
    start = source.index("                let process = said(")
    end = source.index("\n            }", start)
    source = source[:start]+"""                let caps = evidence.strip_prefix("capacity ").map(|values|
                    values.split(',').map(or_none).collect::<Result<Vec<Option<u32>>, _>>()
                ).transpose().map_err(refused)?;
                let one = or_none(most).map_err(refused)?;
                tape.cores(process, one, caps.as_deref());
                #[cfg(harvest)] {
                    let row = said(&mut processes, process);
                    if let Some(c) = caps {row.capacities = c;}
                    row.most = one;
                }""" + source[end:]
    source = source.replace("                said(&mut processes, process).counting = Some(opened);",
                            """                tape.counters(process, opened);
                #[cfg(harvest)] {
                    said(&mut processes, process).counting = Some(opened);
                }""")
    start = source.index("                let key = (process, workload, held, executor);")
    end = source.index("                let read = block(cells",start)
    source = source[:start]+"""                let number = read::<usize>(n).map_err(refused)?;
                let Some(at) = order.next() else {
                    return Err(refused("a set's blocks are numbered in order".into()));
                };
                if at == sets.len() {
                    sets.push(Set {process:process.into(),workload:workload.into(),held,
                                   executor:executor.into(),blocks:vec![]});
                }
""" + source[end:]
    start = source.index("                held_to(&read")
    end = source.index("                sets[at].blocks.push",start)
    source = source[:start]+"""                tape.push(process, line, at, number-1, held, &read);
                #[cfg(harvest)] {
                    let row = said(&mut processes, process);
                    tape.reference(held_to(&read, &sets[at], row, frames), row.most);
                }
""" + source[end:]
    return source + Path("oracle/adapter/record.in").read_text() + Path("oracle/adapter/sets.in").read_text()
