def driver(here,src):
    obs=(src/'apple/src/observation.rs').read_text()
    read=(src/'scene/src/read.rs').read_text()
    text=(here/'points.rs').read_text()
    for key,start,end in [('STOCK_FRAME','    pub fn window_frame(', '\n    }'),('STOCK_HIT','    fn hit_in(', '\n    }'),('STOCK_TAKES','pub(crate) fn takes(', '\n}')]:
        pos=read.index(start)
        text=text.replace(key,read[pos:read.index(end,pos)+len(end)])
    a=obs.index('        let (mut x, mut y, w, h)')
    return text.replace('STOCK_PROBES',obs[a:obs.index('\n    }\n    let ax',a)])
