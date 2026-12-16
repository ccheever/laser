// Contracts that reach plan tables the corpus leaves empty: looks (a
// node's literal :hover and :focus-visible rows), sequences, resource pages with a previous cursor, and
// route guards. Each is lowered with its source map and recorded.
pub const CONTRACTS: &[(&str, &str)] = &[
    (
        "looks_in_rows",
        r#"component App
  state items: number[] = [1, 2, 3]
  state limit = 1
  view
    column
      button appearance="none"
        :hover
          opacity=0.5
        text "top"
      for item in items key=item
        button appearance="none" opacity=(items.filter(x => x > item).length > 0 ? 0.5 : 1)
          :hover
            opacity=0.25
          :focus-visible
            scale=2
          text `${item}`
"#,
    ),
    (
        "sequence_gated",
        r#"component App:
  state ready = false
  state count = 0
  state tempo = 120
  state notes: number[] = [1, 2, 3]
  action done:
    ready = false
  action go:
    ready = true
    count = count + 1
  sequence melody when ready key=count:
    play([], bpm=tempo + notes.filter(n => n > 1).length, ended=done)
  view:
    button press=go:
      text "go"
"#,
    ),
    (
        "pages_previous",
        r#"type Page = {
  items: number[4],
  after: string?,
}
type Query = {
  term: string,
  after: string?,
}

component App:
  state term = "new"
  state visible = true
  state accept = true
  resource feed = read(Query(term=term, after=cursor))
    pages cursor: string
    next (page, prev) => accept && page.items.filter(x => x > 0).length > 0 ? page.after : prev
    limit 3
    when visible
    as shape Page
  derive rows = feed.map(p => p.items).flat()
  action advance:
    more feed
  view:
    text rows.length.toString()
"#,
    ),
    (
        "pages_single",
        r#"component App:
  resource feed = read(cursor)
    pages cursor: string
    next page => some(page)
    limit 3
    as shape string
  view:
    text feed.length.toString()
"#,
    ),
    // The previous cursor is next's second parameter; mapping its field
    // makes the next expression's steps depend on that cursor.
    (
        "pages_cursor_bounded",
        r#"type Cursor = { ids: string[2] }
component App:
  resource feed = read((c?.ids ?? []).map(i => i))
    pages c: Cursor
    next (p, prev) => (prev?.ids ?? []).map(i => i).length > 0 ? none : some(Cursor(ids=[p]))
    limit 2
    as shape string
  view:
    text feed.length.toString()
"#,
    ),
    (
        "pages_cursor_unbounded",
        r#"type Cursor = { ids: string[] }
component App:
  resource feed = read((c?.ids ?? []).map(i => i))
    pages c: Cursor
    next (p, prev) => (prev?.ids ?? []).map(i => i).length > 0 ? none : some(Cursor(ids=[p]))
    limit 2
    as shape string
  view:
    text feed.length.toString()
"#,
    ),
    // A reload carries the slots of a lone when arm under a named tab
    // panel whose nearest navigation root has a back target.
    (
        "tabs_carried",
        r#"component App:
  state selected = "a"
  state on = true
  state shown = true
  view:
    main navigationKey=selected navigationBack="back":
      column role="tabpanel" id="panel-a":
        if on:
          Counter()
      column role="tabpanel" id="panel-b":
        text "two children"
        if on:
          Counter()
      column role="tabpanel":
        if on:
          Counter()
      column id="panel-d":
        if on:
          Counter()
      if on:
        column role="tabpanel" id="panel-e":
          if shown:
            Counter()

component Counter:
  state items: number[] = [1, 2]
  action add:
    items = items.concat([3])
  view:
    column:
      button "add" press=add
      for i in items key=i:
        text `${i}`
"#,
    ),
    (
        "tabs_no_back",
        r#"component App:
  state selected = "a"
  state on = true
  state shown = true
  view:
    main navigationKey=selected:
      column role="tabpanel" id="panel-a":
        if on:
          Counter()
      column role="tabpanel" id="panel-b":
        text "two children"
        if on:
          Counter()
      column role="tabpanel":
        if on:
          Counter()
      column id="panel-d":
        if on:
          Counter()
      if on:
        column role="tabpanel" id="panel-e":
          if shown:
            Counter()

component Counter:
  state items: number[] = [1, 2]
  action add:
    items = items.concat([3])
  view:
    column:
      button "add" press=add
      for i in items key=i:
        text `${i}`
"#,
    ),
    (
        "tabs_no_root",
        r#"component App:
  state selected = "a"
  state on = true
  state shown = true
  view:
    main:
      column role="tabpanel" id="panel-a":
        if on:
          Counter()
      column role="tabpanel" id="panel-b":
        text "two children"
        if on:
          Counter()
      column role="tabpanel":
        if on:
          Counter()
      column id="panel-d":
        if on:
          Counter()
      if on:
        column role="tabpanel" id="panel-e":
          if shown:
            Counter()

component Counter:
  state items: number[] = [1, 2]
  action add:
    items = items.concat([3])
  view:
    column:
      button "add" press=add
      for i in items key=i:
        text `${i}`
"#,
    ),
    // The walk to the nearest navigation root passes through regions,
    // and the first region holds the panel. A nested key without a back
    // target is the nearest root and carries nothing.
    (
        "tabs_nested",
        r#"component App:
  state selected = "a"
  state on = true
  state shown = true
  view:
    main navigationKey=selected navigationBack="back":
      column navigationKey="inner":
        if on:
          column:
            column role="tabpanel" id="panel-e":
              if shown:
                Counter()
        if shown:
          text "after"
      column role="tabpanel" id="panel-f":
        if on:
          Counter()

component Counter:
  state items: number[] = [1, 2]
  action add:
    items = items.concat([3])
  view:
    column:
      button "add" press=add
      for i in items key=i:
        text `${i}`
"#,
    ),
    (
        "tabs_nested_no_root",
        r#"component App:
  state selected = "a"
  state on = true
  state shown = true
  view:
    main:
      column:
        if on:
          column:
            column role="tabpanel" id="panel-e":
              if shown:
                Counter()
        if shown:
          text "after"
      column role="tabpanel" id="panel-f":
        if on:
          Counter()

component Counter:
  state items: number[] = [1, 2]
  action add:
    items = items.concat([3])
  view:
    column:
      button "add" press=add
      for i in items key=i:
        text `${i}`
"#,
    ),
    // A component used once under a lone when arm of a named tab panel
    // owns its slots in that arm, so a reload carries them. The lowering
    // shapes the arm differently when the root authors navigationBack,
    // and a panel without an id carries nothing.
    (
        "tabs_single_use",
        r#"component App:
  state selected = "a"
  state on = true
  view:
    main navigationKey=selected navigationBack="back":
      column role="tabpanel" id="panel-a":
        if on:
          Single()

component Single:
  state items: number[] = [1, 2]
  action add:
    items = items.concat([3])
  view:
    column:
      button "add" press=add
      for i in items key=i:
        text `${i}`
"#,
    ),
    (
        "tabs_single_use_no_back",
        r#"component App:
  state selected = "a"
  state on = true
  view:
    main navigationKey=selected:
      column role="tabpanel" id="panel-a":
        if on:
          Single()

component Single:
  state items: number[] = [1, 2]
  action add:
    items = items.concat([3])
  view:
    column:
      button "add" press=add
      for i in items key=i:
        text `${i}`
"#,
    ),
    (
        "tabs_single_use_no_id",
        r#"component App:
  state selected = "a"
  state on = true
  view:
    main navigationKey=selected:
      column role="tabpanel":
        if on:
          Single()

component Single:
  state items: number[] = [1, 2]
  action add:
    items = items.concat([3])
  view:
    column:
      button "add" press=add
      for i in items key=i:
        text `${i}`
"#,
    ),
    // A when arm over a list's length bounds the loop it guards; a limit
    // outside 0..=u32::MAX is no bound.
    (
        "guard_limits",
        r#"component App:
  state items: number[] = [1]
  action add:
    items = items.concat([items.length + 1])
  view:
    column:
      button "add" press=add
      if items.length <= 5000000000:
        for i in items key=i:
          text "row"
      if items.length < -1:
        for i in items key=i:
          text "row"
      if items.length <= 10.5:
        for i in items key=i:
          text "row"
      if items.length < 10.5:
        for i in items key=i:
          text "row"
      if items.length < 0.5:
        for i in items key=i:
          text "row"
      if items.length <= 4294967295:
        for i in items key=i:
          text "row"
"#,
    ),
    // A match bound is the element of its subject; a when arm has none.
    (
        "match_literal_bound",
        r#"component App:
  state on = true
  action flip:
    on = !on
  view:
    column:
      button "flip" press=flip
      match (on ? some([1, 2, 3]) : none):
        some(xs):
          for x in xs key=x:
            text `${x}`
        none:
          text "none"
      if on:
        text "on"
"#,
    ),
    // State owned by a component used under a `for` starts from its
    // initializer joined with what its writers store: the inner lists
    // are at most seven long.
    (
        "owned_slot_shapes",
        r#"component App:
  view:
    column:
      for r in [1, 2, 3] key=r:
        Row(n=r)

component Row:
  props:
    n: number
  state groups: number[][] = [[1, 2], [n]]
  state other: number[][] = [[1]]
  action grow:
    groups = [[1, 2, 3, 4, 5, 6, 7]]
  view:
    column:
      button press=grow:
        text `${n}`
      for g in groups key=g.length:
        for x in g key=x:
          text `${x}`
      for g in other key=g.length:
        for x in g key=x:
          text `${x}`
"#,
    ),
    // A root derive's shape reaches its readers: the inner lists are at
    // most three long.
    (
        "derive_shapes",
        r#"component App:
  state on = true
  derive groups = on ? [[1, 2], [3, 4, 5]] : [[1]]
  action flip:
    on = !on
  view:
    column:
      button "flip" press=flip
      for g in groups key=g.length:
        for x in g key=x:
          text `${x}`
"#,
    ),
    // Four nested loops of 100,000 rows each: an instance count past the
    // compiler's counting range that no input names.
    (
        "rows_over_limit",
        r#"component App:
  view:
    column:
      for a in range(100000) key=a:
        for b in range(100000) key=b:
          for c in range(100000) key=c:
            for d in range(100000) key=d:
              text "x"
"#,
    ),
    // A four-arm view match is three When regions with the match's span.
    // Each evaluates the subject, whose filter makes the same warning:
    // the compiler reports it once.
    (
        "match_arms_share_span",
        r#"enum Load = Ready | Failed | Waiting | Gone
component App:
  state items: number[] = [1]
  action add:
    items = items.concat([1])
  view:
    column:
      button "add" press=add
      match (items.filter(x => x > 1).length > 0 ? Load.Ready : Load.Failed):
        Ready:
          text "ready"
        Failed:
          text "failed"
        Waiting:
          text "waiting"
        Gone:
          text "gone"
"#,
    ),
    // Only prop bindings mark navigation: a computed border radius sets
    // style ids 51 and 52, the numbers of navigationKey and
    // navigationBack among props, and a border width sets style 44, the
    // number of id. None of them makes this panel's root carry its slots.
    (
        "tabs_style_ids",
        r#"component App:
  state on = true
  view:
    main border-radius=(on ? 8 : 4):
      column role="tabpanel" id="panel-a" border-right-width=(on ? 1 : 2):
        if on:
          Counter()

component Counter:
  state items: number[] = [1, 2]
  action add:
    items = items.concat([3])
  view:
    column:
      button "add" press=add
      for i in items key=i:
        text `${i}`
"#,
    ),
];
