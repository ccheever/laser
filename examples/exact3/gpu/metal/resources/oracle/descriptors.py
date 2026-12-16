"""Append a unit observer beside the private stock descriptor conversions."""
import re

def observer(root):
    r=(root/"metal/src/resources.rs").read_text()
    result = ["""
#[test]
fn gm_observe_descriptors() {
    use std::io::Write;
    let mut out = std::fs::File::create(std::path::Path::new(env!("TMPDIR")).join("sdk.txt")).unwrap();
"""]
    for group,(fn,typ,metal,pairs) in enumerate(re.findall(r'convert!\((\w+),(\w+),(\w+),(.*)\);',r)):
        for pair in pairs.split(","):
            variant=pair.split("=>")[0]
            v=typ+"::"+variant
            result.append(f'writeln!(out,"gm_resources_enum(group: {group}, tag: {{}})=={{}}", {v} as u32, {fn}({v}).0).unwrap();')
    for v in ["One","Two","Four"]:
        result.append(f'writeln!(out,"gm_resources_enum(group: 5, tag: {{}})=={{}}", SampleCount::{v} as u32, samples(SampleCount::{v})).unwrap();')
    result.append("""
    for d in [AddressMode::ClampToEdge,AddressMode::Repeat,AddressMode::MirrorRepeat] {
        for min in [Filter::Nearest,Filter::Linear] {
            for mag in [Filter::Nearest,Filter::Linear] {
                for mipmap in [Filter::Nearest,Filter::Linear] {
                    let sampler = SamplerDesc { address:d.clone(),min:min.clone(),mag:mag.clone(),mipmap,compare:None };
                    let d=&sampler;
                    let s=ffi::sampler_descriptor().unwrap();
                    let anisotropy=13u8;
""")
    result.append(r[r.index("    let address = match"):r.index("    device.newSamplerState")])
    result.append("""
                    writeln!(out,"gm_test_sampler(address: {}, low: {}, high: {}, mip: {}, mode: {}, a: {}, b: {}, m: {}, compare: {}, anisotropy: {})",
                             d.address as u32,d.min as u32,d.mag as u32,d.mipmap as u32,s.sAddressMode().0,s.minFilter().0,s.magFilter().0,s.mipFilter().0,s.compareFunction().0,s.maxAnisotropy()).unwrap();
                }
            }
        }
    }
}
""")
    return "\n".join(result)
