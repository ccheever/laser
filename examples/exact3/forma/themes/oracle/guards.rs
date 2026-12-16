use exact_forma::{import::{astryx,shadcn,tailwind},Vocab};
fn main(){
    let d=exact_forma::parse("forma app\n").unwrap();
    let v=Vocab::default();
    let json=r##"{"light":{"--color-surface.body":"red","--spacing-2":"2px","--color-accent":"#fff"},"dark":{"--color-surface.body":"blue","--color-accent":"#000","--spacing-2":"2px"},"local":{"a":"red"}}"##;
    println!("{:?}",astryx::import(json,"a",&d,&v));
    let long=format!(":root{{--{}:red}}","a".repeat(260));
    for css in [":root{--background:red;--foreground:0 10% 50%;--card:#fff;--primary:#0af;--border:#ddd}",
        ":root{--gap:10px;--radius:8px;--offset:1px}",
        ".theme-x{--radius:3px;--side:var(--radius)}:root{--radius:1px;--side:var(--radius)}",
        ":root{--radius:1px;--side:var(--radius);--primary:red;--background:blue}",
        ":root{--x:currentColor;--y:inherit;--z:color(display-p3 0 1 0);--k:color-mix(in srgb, red, blue);--m:var(--foo);--j:;--n:transparent}",&long]{
        println!("{:?}",shadcn::import(css,"x",&d,&v))
    }
    for css in ["@theme{--color-a: red;--color-b:var(--color-a);--spacing-1:2px;--spacing-2:var(--spacing-1);--text-sm:1rem;--text-sm--line-height:calc(1 + 1)}",
        "@custom-variant dark (.other);@theme {--color-a:red}@variant dark{--color-a:blue}",
        "@theme{--color-a:red;--color-a:blue;--color-*:initial;--color-z:green}"]{
        println!("{:?}",tailwind::import(css,"t",&d));
        println!("{:?}",tailwind::import_with(css,"t",&d,&v))
    }
}
