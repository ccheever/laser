#[derive(Default,Copy,Clone)]
struct Turn {
    op: u32,
    mode: u32,
    dir: u32,
    child_mode: u32,
    side: u32,
    clear: u32,
    own: u32,
    items: u32,
    position: u32,
    have_rules: bool,
    rtl_rule: bool,
    auto_width: bool,
    auto_height: bool,
    auto_top: bool,
    auto_right: bool,
    auto_bottom: bool,
    auto_left: bool,
    intrinsic: bool,
    min_kw: bool,
    max_kw: bool,
    definite: bool,
    independent: bool,
    mt: i32,
    mr: i32,
    mb: i32,
    ml: i32,
    start: i32,
    inner: i32,
    size: i32,
    edges: i32,
    ox: i32,
    oy: i32,
    floor: i32,
    has_inner: bool,
    has_size: bool,
    has_floor: bool,
    has_origin: bool,
    count: u64,
    separate: bool,
    measured_leaf: bool,
    aligned_rule: bool,
    is_aligned: bool,
    has_w: bool,
    has_h: bool,
    w: i32,
    h: i32,
    minimum: i32,
    low: i32,
    high: i32,
    min_content: i32,
    max_content: i32,
    children_empty: bool,
    text_empty: bool,
    leaf: bool,
    has_bl: bool,
    has_br: bool,
    has_end: bool,
    bl: i32,
    br: i32,
    end_y: i32,
    fw: i32,
    fh: i32,
    frag_y: i32,
    fp: i32,
    fnn: i32,
    dx: i32,
    dy: i32,
    has_frag_y: bool,
    collapses: bool,
    has_out: bool,
    unproved: bool,
    bad_shift: bool,
    out_id: u32,
    export_count: u64,
    rx: i32,
    ry: i32,
    rw: i32,
    rh: i32,
    rside: u32,
    stage: u32,
    justify: u32,
    bfc: bool,
    floating: bool,
    adjoins: bool,
    clears: bool,
    has_clear: bool,
    has_next: bool,
    has_preferred: bool,
    assumed: bool,
    assumed_has_id: bool,
    assumed_collapse: bool,
    assumed_id: u32,
    positive: i32,
    negative: i32,
    base: i32,
    y: i32,
    x: i32,
    clearance: i32,
    left: i32,
    right: i32,
    next_y: i32,
    required: i32,
    preferred: i32,
    min_inline: i32,
    max_inline: i32,
    probe: i32,
    assumed_y: i32,
    export_x: i32,
    export_y: i32,
    scan: u64,
    attempts: u64,
    has_ex: bool,
    ex_id: u32,
    set_offer: bool,
    set_inline: bool,
    set_block: bool,
    share: bool,
    reset_ex: bool,
    get_ex: bool,
    has_child_floor: bool,
    set_origin: bool,
    offer: i32,
    fixed_inline: i32,
    fixed_block: i32,
    child_floor: i32,
    space_pos: i32,
    space_neg: i32,
    bx: i32,
    by: i32,
    parent_adjoins: bool,
    content: bool,
    cleared: bool,
    measured: bool,
    has_top: bool,
    has_left: bool,
    has_right: bool,
    pending_p: i32,
    pending_n: i32,
    leading_p: i32,
    leading_n: i32,
    resolved: i32,
    extent: i32,
    float_bottom: i32,
    float_top: i32,
    bottom_left: i32,
    bottom_right: i32,
    cursor: i64,
    indexed: u64,
    scroll_request: bool,
    next_request: bool,
    metric_request: bool,
    band_request: bool,
    place: bool,
    scroll_trim: bool,
    ask_empty: bool,
    ask_shift: bool,
    baseline: bool,
    check_resume: bool,
    publish: bool,
    qy: i32,
    qb: i32,
    px: i32,
    py: i32,
    vx: i32,
    vy: i32,
    ex_x: i32,
    ex_y: i32,
    ex_w: i32,
    ex_h: i32,
    ex_side: u32,
    action: u32,
}
type Packet=[u32;177];
impl Turn {
    fn pack(&self)->Packet {
        let s=self;let mut row=[0;177];
        row[0]=s.op;
        row[1]=s.mode;
        row[2]=s.dir;
        row[3]=s.child_mode;
        row[4]=s.side;
        row[5]=s.clear;
        row[6]=s.own;
        row[7]=s.items;
        row[8]=s.position;
        row[9]=s.have_rules as u32;
        row[10]=s.rtl_rule as u32;
        row[11]=s.auto_width as u32;
        row[12]=s.auto_height as u32;
        row[13]=s.auto_top as u32;
        row[14]=s.auto_right as u32;
        row[15]=s.auto_bottom as u32;
        row[16]=s.auto_left as u32;
        row[17]=s.intrinsic as u32;
        row[18]=s.min_kw as u32;
        row[19]=s.max_kw as u32;
        row[20]=s.definite as u32;
        row[21]=s.independent as u32;
        row[22]=s.mt as u32;
        row[23]=s.mr as u32;
        row[24]=s.mb as u32;
        row[25]=s.ml as u32;
        row[26]=s.start as u32;
        row[27]=s.inner as u32;
        row[28]=s.size as u32;
        row[29]=s.edges as u32;
        row[30]=s.ox as u32;
        row[31]=s.oy as u32;
        row[32]=s.floor as u32;
        row[33]=s.has_inner as u32;
        row[34]=s.has_size as u32;
        row[35]=s.has_floor as u32;
        row[36]=s.has_origin as u32;
        row[38]=(s.count>>32) as u32;
        row[37]=s.count as u32;
        row[39]=s.separate as u32;
        row[40]=s.measured_leaf as u32;
        row[41]=s.aligned_rule as u32;
        row[42]=s.is_aligned as u32;
        row[43]=s.has_w as u32;
        row[44]=s.has_h as u32;
        row[45]=s.w as u32;
        row[46]=s.h as u32;
        row[47]=s.minimum as u32;
        row[48]=s.low as u32;
        row[49]=s.high as u32;
        row[50]=s.min_content as u32;
        row[51]=s.max_content as u32;
        row[52]=s.children_empty as u32;
        row[53]=s.text_empty as u32;
        row[54]=s.leaf as u32;
        row[55]=s.has_bl as u32;
        row[56]=s.has_br as u32;
        row[57]=s.has_end as u32;
        row[58]=s.bl as u32;
        row[59]=s.br as u32;
        row[60]=s.end_y as u32;
        row[61]=s.fw as u32;
        row[62]=s.fh as u32;
        row[63]=s.frag_y as u32;
        row[64]=s.fp as u32;
        row[65]=s.fnn as u32;
        row[66]=s.dx as u32;
        row[67]=s.dy as u32;
        row[68]=s.has_frag_y as u32;
        row[69]=s.collapses as u32;
        row[70]=s.has_out as u32;
        row[71]=s.unproved as u32;
        row[72]=s.bad_shift as u32;
        row[73]=s.out_id;
        row[75]=(s.export_count>>32) as u32;
        row[74]=s.export_count as u32;
        row[76]=s.rx as u32;
        row[77]=s.ry as u32;
        row[78]=s.rw as u32;
        row[79]=s.rh as u32;
        row[80]=s.rside;
        row[81]=s.stage;
        row[82]=s.justify;
        row[83]=s.bfc as u32;
        row[84]=s.floating as u32;
        row[85]=s.adjoins as u32;
        row[86]=s.clears as u32;
        row[87]=s.has_clear as u32;
        row[88]=s.has_next as u32;
        row[89]=s.has_preferred as u32;
        row[90]=s.assumed as u32;
        row[91]=s.assumed_has_id as u32;
        row[92]=s.assumed_collapse as u32;
        row[93]=s.assumed_id;
        row[94]=s.positive as u32;
        row[95]=s.negative as u32;
        row[96]=s.base as u32;
        row[97]=s.y as u32;
        row[98]=s.x as u32;
        row[99]=s.clearance as u32;
        row[100]=s.left as u32;
        row[101]=s.right as u32;
        row[102]=s.next_y as u32;
        row[103]=s.required as u32;
        row[104]=s.preferred as u32;
        row[105]=s.min_inline as u32;
        row[106]=s.max_inline as u32;
        row[107]=s.probe as u32;
        row[108]=s.assumed_y as u32;
        row[109]=s.export_x as u32;
        row[110]=s.export_y as u32;
        row[112]=(s.scan>>32) as u32;
        row[111]=s.scan as u32;
        row[114]=(s.attempts>>32) as u32;
        row[113]=s.attempts as u32;
        row[115]=s.has_ex as u32;
        row[116]=s.ex_id;
        row[117]=s.set_offer as u32;
        row[118]=s.set_inline as u32;
        row[119]=s.set_block as u32;
        row[120]=s.share as u32;
        row[121]=s.reset_ex as u32;
        row[122]=s.get_ex as u32;
        row[123]=s.has_child_floor as u32;
        row[124]=s.set_origin as u32;
        row[125]=s.offer as u32;
        row[126]=s.fixed_inline as u32;
        row[127]=s.fixed_block as u32;
        row[128]=s.child_floor as u32;
        row[129]=s.space_pos as u32;
        row[130]=s.space_neg as u32;
        row[131]=s.bx as u32;
        row[132]=s.by as u32;
        row[133]=s.parent_adjoins as u32;
        row[134]=s.content as u32;
        row[135]=s.cleared as u32;
        row[136]=s.measured as u32;
        row[137]=s.has_top as u32;
        row[138]=s.has_left as u32;
        row[139]=s.has_right as u32;
        row[140]=s.pending_p as u32;
        row[141]=s.pending_n as u32;
        row[142]=s.leading_p as u32;
        row[143]=s.leading_n as u32;
        row[144]=s.resolved as u32;
        row[145]=s.extent as u32;
        row[146]=s.float_bottom as u32;
        row[147]=s.float_top as u32;
        row[148]=s.bottom_left as u32;
        row[149]=s.bottom_right as u32;
        row[151]=(s.cursor>>32) as u32;
        row[150]=s.cursor as u32;
        row[153]=(s.indexed>>32) as u32;
        row[152]=s.indexed as u32;
        row[154]=s.scroll_request as u32;
        row[155]=s.next_request as u32;
        row[156]=s.metric_request as u32;
        row[157]=s.band_request as u32;
        row[158]=s.place as u32;
        row[159]=s.scroll_trim as u32;
        row[160]=s.ask_empty as u32;
        row[161]=s.ask_shift as u32;
        row[162]=s.baseline as u32;
        row[163]=s.check_resume as u32;
        row[164]=s.publish as u32;
        row[165]=s.qy as u32;
        row[166]=s.qb as u32;
        row[167]=s.px as u32;
        row[168]=s.py as u32;
        row[169]=s.vx as u32;
        row[170]=s.vy as u32;
        row[171]=s.ex_x as u32;
        row[172]=s.ex_y as u32;
        row[173]=s.ex_w as u32;
        row[174]=s.ex_h as u32;
        row[175]=s.ex_side;
        row[176]=s.action;
        row
    }
    fn unpack(row:&Packet)->Self {
        Self {
            op: row[0],
            mode: row[1],
            dir: row[2],
            child_mode: row[3],
            side: row[4],
            clear: row[5],
            own: row[6],
            items: row[7],
            position: row[8],
            have_rules: row[9]!=0,
            rtl_rule: row[10]!=0,
            auto_width: row[11]!=0,
            auto_height: row[12]!=0,
            auto_top: row[13]!=0,
            auto_right: row[14]!=0,
            auto_bottom: row[15]!=0,
            auto_left: row[16]!=0,
            intrinsic: row[17]!=0,
            min_kw: row[18]!=0,
            max_kw: row[19]!=0,
            definite: row[20]!=0,
            independent: row[21]!=0,
            mt: row[22] as i32,
            mr: row[23] as i32,
            mb: row[24] as i32,
            ml: row[25] as i32,
            start: row[26] as i32,
            inner: row[27] as i32,
            size: row[28] as i32,
            edges: row[29] as i32,
            ox: row[30] as i32,
            oy: row[31] as i32,
            floor: row[32] as i32,
            has_inner: row[33]!=0,
            has_size: row[34]!=0,
            has_floor: row[35]!=0,
            has_origin: row[36]!=0,
            count: (row[37] as u64) | ((row[38] as u64)<<32),
            separate: row[39]!=0,
            measured_leaf: row[40]!=0,
            aligned_rule: row[41]!=0,
            is_aligned: row[42]!=0,
            has_w: row[43]!=0,
            has_h: row[44]!=0,
            w: row[45] as i32,
            h: row[46] as i32,
            minimum: row[47] as i32,
            low: row[48] as i32,
            high: row[49] as i32,
            min_content: row[50] as i32,
            max_content: row[51] as i32,
            children_empty: row[52]!=0,
            text_empty: row[53]!=0,
            leaf: row[54]!=0,
            has_bl: row[55]!=0,
            has_br: row[56]!=0,
            has_end: row[57]!=0,
            bl: row[58] as i32,
            br: row[59] as i32,
            end_y: row[60] as i32,
            fw: row[61] as i32,
            fh: row[62] as i32,
            frag_y: row[63] as i32,
            fp: row[64] as i32,
            fnn: row[65] as i32,
            dx: row[66] as i32,
            dy: row[67] as i32,
            has_frag_y: row[68]!=0,
            collapses: row[69]!=0,
            has_out: row[70]!=0,
            unproved: row[71]!=0,
            bad_shift: row[72]!=0,
            out_id: row[73],
            export_count: (row[74] as u64) | ((row[75] as u64)<<32),
            rx: row[76] as i32,
            ry: row[77] as i32,
            rw: row[78] as i32,
            rh: row[79] as i32,
            rside: row[80],
            stage: row[81],
            justify: row[82],
            bfc: row[83]!=0,
            floating: row[84]!=0,
            adjoins: row[85]!=0,
            clears: row[86]!=0,
            has_clear: row[87]!=0,
            has_next: row[88]!=0,
            has_preferred: row[89]!=0,
            assumed: row[90]!=0,
            assumed_has_id: row[91]!=0,
            assumed_collapse: row[92]!=0,
            assumed_id: row[93],
            positive: row[94] as i32,
            negative: row[95] as i32,
            base: row[96] as i32,
            y: row[97] as i32,
            x: row[98] as i32,
            clearance: row[99] as i32,
            left: row[100] as i32,
            right: row[101] as i32,
            next_y: row[102] as i32,
            required: row[103] as i32,
            preferred: row[104] as i32,
            min_inline: row[105] as i32,
            max_inline: row[106] as i32,
            probe: row[107] as i32,
            assumed_y: row[108] as i32,
            export_x: row[109] as i32,
            export_y: row[110] as i32,
            scan: (row[111] as u64) | ((row[112] as u64)<<32),
            attempts: (row[113] as u64) | ((row[114] as u64)<<32),
            has_ex: row[115]!=0,
            ex_id: row[116],
            set_offer: row[117]!=0,
            set_inline: row[118]!=0,
            set_block: row[119]!=0,
            share: row[120]!=0,
            reset_ex: row[121]!=0,
            get_ex: row[122]!=0,
            has_child_floor: row[123]!=0,
            set_origin: row[124]!=0,
            offer: row[125] as i32,
            fixed_inline: row[126] as i32,
            fixed_block: row[127] as i32,
            child_floor: row[128] as i32,
            space_pos: row[129] as i32,
            space_neg: row[130] as i32,
            bx: row[131] as i32,
            by: row[132] as i32,
            parent_adjoins: row[133]!=0,
            content: row[134]!=0,
            cleared: row[135]!=0,
            measured: row[136]!=0,
            has_top: row[137]!=0,
            has_left: row[138]!=0,
            has_right: row[139]!=0,
            pending_p: row[140] as i32,
            pending_n: row[141] as i32,
            leading_p: row[142] as i32,
            leading_n: row[143] as i32,
            resolved: row[144] as i32,
            extent: row[145] as i32,
            float_bottom: row[146] as i32,
            float_top: row[147] as i32,
            bottom_left: row[148] as i32,
            bottom_right: row[149] as i32,
            cursor: (row[150] as i64) | ((row[151] as i64)<<32),
            indexed: (row[152] as u64) | ((row[153] as u64)<<32),
            scroll_request: row[154]!=0,
            next_request: row[155]!=0,
            metric_request: row[156]!=0,
            band_request: row[157]!=0,
            place: row[158]!=0,
            scroll_trim: row[159]!=0,
            ask_empty: row[160]!=0,
            ask_shift: row[161]!=0,
            baseline: row[162]!=0,
            check_resume: row[163]!=0,
            publish: row[164]!=0,
            qy: row[165] as i32,
            qb: row[166] as i32,
            px: row[167] as i32,
            py: row[168] as i32,
            vx: row[169] as i32,
            vy: row[170] as i32,
            ex_x: row[171] as i32,
            ex_y: row[172] as i32,
            ex_w: row[173] as i32,
            ex_h: row[174] as i32,
            ex_side: row[175],
            action: row[176],
        }
    }
}
