"""Install extra probes alongside the normal storage example in scratch."""
from pathlib import Path


def install(root,integrated):
    ex=root/'examples'
    # Keep the lead's stock format strings, inputs and stderr capture.
    # Only the integrated child receives the three typed message sites.
    source=Path('shared/oracle/dispatch.rs').read_text()
    expected=Path('shared/oracle/dispatch.txt').read_text()
    marker='        let at = format!'
    end=source.index('        return;',source.index(marker))
    typed=source[:source.index(marker)]+"""        match i/8 {
            0 => exact_kernel_style::storage_diagnostic(0,text,line,column),
            1 => exact_kernel_style::storage_diagnostic(1,text,0,0),
            2 => exact_kernel_style::storage_diagnostic(2,"",line,0),
            _ => exact_kernel_style::storage_diagnostic(3,text,0,0),
        }
"""+source[end:]
    typed=typed[typed.index('fn main()'):]
    if integrated:
        lib=root/'src/lib.rs'
        lib.write_text(lib.read_text().replace('fn storage_diagnostic(', '#[doc(hidden)]\npub fn storage_diagnostic('))
        source=typed
    source=source.replace('fn main()', 'pub fn run()').replace('args().nth(1)','args().nth(2)')
    source=source.replace('.arg(i.to_string())','.arg("messages").arg(i.to_string())')
    (ex/'storage_messages.inc').write_text(source)
    (ex/'storage_messages.txt').write_text(expected)
    resolver=Path(__file__).with_name('resolve_rows.rs').read_text()
    (ex/'storage_resolver.inc').write_text(resolver.replace('fn main()', 'pub fn run()'))
