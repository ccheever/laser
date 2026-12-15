use exact_plan_kernel_helpers as kh;
use kh::uses::Uses;

fn mask(u: Uses) -> u64 {
    u.iter().fold(0, |bits, c| bits | (1 << c as u32))
}

fn emit(group: &str, data: &[u8], result: u64, expected: &[u8]) {
    let hex = |s: &[u8]| s.iter().map(|b| format!("{b:02x}")).collect::<String>();
    println!("{group}\t{}\t{result}\t{}", hex(data), hex(expected));
}

fn grants() {
    let test = |s: &str| emit("grant",s.as_bytes(),mask(Uses::NONE.with_grants(s)),b"");
    for policy in ["user-presence","biometry-any","biometry-current-set","device-credential"] {
        for optional in ["", " optional"] {
            test(&format!("secret.keep token {policy}{optional}\ndevice.local-auth purpose.lock"));
        }
    }
    for line in ["","secret.keep token","device.local-auth purpose.lock","net.fetch https://example.test",
        "fs.read app:/data\nfs.write app:/data","  sqlite.open app:/data/notes.db\n",
        "auth.session https://example.test","auth.callback app:/oauth",
        "secret.keep a user-presence optional optional","secret.keep a nonsense",
        "secret.keep a user-presence apple.orWatch android.strongBox",
        "doc.keep","net.dns-sd x","net.listen\tx","browser.automation","payment.google-pay",
        "payment.apple-pay a","surface.read x","surface.write x","runtime.x","env.launch x",
        "process.spawn x","env.read login:x","secret.hold a","auth.sessionx","\u{3000}sqlite.open\r\n",
        "surface.read","doc.keep x","net.dns-sd\tx","env.read x","\n #comment"] {test(line)}
    let pool=["auth.session x","secret.keep a user-presence","sqlite.open a","runtime.x","env.launch x","fs.write foo"];
    let mut seed=0x5ea1u32;
    for _ in 0..16 {
        let mut lines=vec![];
        for _ in 0..4 {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            lines.push(pool[seed as usize % pool.len()]);
        }
        test(&lines.join("\n"));
    }
}
fn main(){
    grants();
}
