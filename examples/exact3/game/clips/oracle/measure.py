# Use the test's actual fixture, modes, tick counts, repetitions and reader.
# Compare each sample before it is rounded into the timing accumulator.
measure=(game/crate/"tests/measure.rs").read_text()
measure=measure[measure.index("use exact_game_clips"):]
a=measure.index("#[test]")
b=measure.index("    for (mode, rate)",a)
projection=(here/"oracle/adapter/draft.rs").read_text()
projection=projection[projection.index("    let mut keys"):projection.index("    let ticks:",projection.index("    let mut keys"))]
projection=projection.replace("in &p.channels","in clip.channels()")
measure=measure[:a]+"""use exact_game_clips::Interp;
#[allow(unused, non_snake_case)]
mod k { include!(env!("LANE_ABI")); }
fn main() {
    let clip=clip();
    let mut compared=0u64;
    let mut modes=0;
"""+projection+measure[b:]
line='sum += sampled.get::<f32>("y").unwrap_or(0.0);'
assert measure.count(line)==1 and measure.count('println!("cursor')==1
measure=measure.replace(line,'''let expected=sampled.get::<f32>("y").unwrap();
                let r=k::gcx_named_sample(clip.length(),cursor.start.0,1_000+t,0.5,rate,mode as u32,&channels,&names,b"y",&keys).unwrap();
                assert!(r.ok && r.x.to_bits()==expected.to_bits(),"{mode:?} {rate} {t} {:?} {expected:?}",r.x);
                compared+=1;
                sum+=expected;''').replace('println!("cursor','modes+=1; eprintln!("cursor')
measure=measure[:measure.rindex("}")]+'''    println!("RESULT {modes} {compared}");
}
'''
(out/"measure_test.rs").write_text(measure)
rustc(out/"measure_test.rs","cursor_check","-C","link-arg="+str(out/"native.o"))
line=run(out/"cursor_check").stdout.splitlines()[-1]
tag,modes,count=line.split()
assert tag=="RESULT" and int(modes)>0 and int(count)>0
evidence["cursor_test"]=dict(modes=int(modes),comparisons=int(count))
