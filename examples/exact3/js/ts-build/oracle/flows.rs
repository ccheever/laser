use exact_js_ts_build::admit_bundle_with_origins;
fn main() {
    println!("from \"admission.lsrk\" import ts_admission, ts_segment");
    for (i, (code, dep)) in [
        ("", false),
        ("const v = 1;", false),
        ("window", false),
        ("function f(){ return window.innerWidth; }\n", true),
        ("const w=window.location;", true),
        ("export function pick(k) { return map[k]; }\n", false),
        (
            "export const f = () => typeof navigator !== 'undefined';",
            false,
        ),
        ("process.env.SECRET", false),
        ("document.body", false),
        ("function f(){return self;}", true),
        ("globalThis.Intl.DateTimeFormat().format(1)", false),
    ]
    .into_iter()
    .enumerate()
    {
        let input = if dep {
            "node_modules/pkg/main.mjs"
        } else {
            "app.ts"
        };
        let mapping = if code.is_empty() { "" } else { "AAAA" };
        let map = serde_json::json!({"version":3,"sources":[input],"mappings":mapping}).to_string();
        let result = admit_bundle_with_origins(code, &map, &[input], Default::default());
        println!("fn test_flow{i}()->bool:\n  facets no_gc, fuel");
        println!(
            "  var r:FixedArray[u32,5]=fixed_new()\n  r[0]={}\n  r[1]={}",
            code.len(),
            dep as u32
        );
        println!("  var job:FixedArray[u32,7]=fixed_new()\n  var state:FixedArray[u32,24]=fixed_new()\n  var tokens:FixedArray[u32,4096]=fixed_new()\n  var cooked:FixedArray[u8,1024]=fixed_new()\n  var report:FixedArray[u8,2048]=fixed_new()\n  var dst:FixedArray[u8,1024]=fixed_new()");
        println!("  let status=ts_admission(s:{},rows:r.as_slice().take({}),grants:0,edit job:job.as_mut_slice(),edit state:state.as_mut_slice(),edit tokens:tokens.as_mut_slice(),edit cooked:cooked.as_mut_slice(),edit report:report.as_mut_slice(),edit dst:dst.as_mut_slice())",literal(code.as_bytes()),if code.is_empty(){0}else{5});
        match result {
            Ok((s, _, c)) => {
                println!("  if status!=0 or job[0]!={} or job[1]!={} or job[2]!={} or job[3]!={}: return false",c.sourcemap_lines,c.admit_bytes,c.admit_segments,c.prelude_bytes);
                println!("  return dst.as_slice().eq_at(0,{})", literal(s.as_bytes()));
            }
            Err(e) => {
                assert_eq!(e.code(), "contract-ts-admission");
                let sym = e.message.split(char::from(96)).nth(1).unwrap();
                println!(
                    "  if status!=6 or job[5]!={} or job[6]!=1: return false",
                    dep as u32
                );
                println!(
                    "  if report.as_slice().read_u32_le(job[4]+20)!={}: return false",
                    sym.len()
                );
                println!(
                    "  return report.as_slice().eq_at(job[4]+28,{})",
                    literal(sym.as_bytes())
                );
            }
        }
    }
    println!("fn test_segment_end()->bool:\n  facets no_gc, fuel\n  var rows:FixedArray[u32,15]=fixed_new()\n  rows[11]=1\n  if ts_segment(rows:rows.as_slice(),start:0)!=2: return false\n  return ts_segment(rows:rows.as_slice(),start:2)==3");
}
