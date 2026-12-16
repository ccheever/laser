from pathlib import Path
here=Path(__file__).resolve().parent

def install(a):
    a.write_text(a.read_text()+'\n'+(here/'view.rs').read_text()+(here/'label.rs').read_text())
    lib=a.parent/'anatomy/library.rs'
    text=lib.read_text()
    start=text.index('/// Texts by literal')
    end=text.index('/// What the button rules',start)
    text=text[:start]+text[end:]
    start=text.index('    let mut labels = std::collections::HashMap::new();')
    end=text.index('    let cx = Buttons',start)
    text=text[:start]+'    let labels = super::AnatomyView::new(&c.view);\n'+text[end:]
    text=text.replace("labels: Labels<'a>", "labels: super::AnatomyView<'a>")
    start=text.index('cx.labels\n')
    end=text.index('\n            }),',start)
    text=text[:start]+'cx.labels.label(id).is_none_or(|(e, bound)| cx.mentions(e, state, &bound))'+text[end:]
    lib.write_text(text)
