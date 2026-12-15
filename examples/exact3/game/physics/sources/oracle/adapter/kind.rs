// K selects the typed producer loan, prior receipt and settlement target.
// Only the provider itself can read its state or spend its budget.
fn read<R: Accepted>(
    request: u32,
    source: &dyn RigidSource<Receipt = R>,
    owner: Entity,
    was: Option<&R>,
    budget: &mut Budget,
    each: &mut dyn FnMut(Change),
) -> Result<(R, bool), Refusal> {
    let mut seen = was.cloned();
    let result = source.revise(&mut seen, budget, each);
    let answer = k::ps_answer(
        request,
        result.is_ok(),
        result == Ok(true),
        seen.is_some(),
        entity(owner),
        seen.as_ref().map_or(0, |r| entity(r.owner())),
    )
    .unwrap();
    match answer {
        8 => Err(result.unwrap_err().into()),
        9 => Err(SourceError::Provenance { owner }.into()),
        1 | 2 | 5 | 6 => Ok((seen.unwrap(), answer & 4 != 0)),
        _ => unreachable!(),
    }
}
fn tiles(
    request: u32,
    input: &Input<'_>,
    owner: Entity,
    was: Option<&TileReceipt>,
    budget: &mut Budget,
    each: &mut dyn FnMut(Change),
) -> Result<(TileReceipt, bool), Refusal> {
    let prior = was.filter(|_| request & 8 != 0);
    match (request & 7, input) {
        (1, Input::TileSource(s)) => read(request, *s, owner, prior, budget, each),
        (
            3,
            Input::Tiles {
                binding,
                motion,
                layer,
                edits,
                watch,
            },
        ) => read(
            request,
            &RigidTiles {
                binding: *binding,
                motion: *motion,
                layer,
                edits,
                watch,
            },
            owner,
            prior,
            budget,
            each,
        ),
        (5, _) => Err(Refusal::local(
            2,
            owner,
            None,
            "height source outside tile registration",
        )),
        _ => unreachable!(),
    }
}
fn heights(
    request: u32,
    input: &Input<'_>,
    owner: Entity,
    was: Option<&HeightReceipt>,
    budget: &mut Budget,
    each: &mut dyn FnMut(Change),
) -> Result<(HeightReceipt, bool), Refusal> {
    let prior = was.filter(|_| request & 8 != 0);
    match (request & 7, input) {
        (2, Input::HeightSource(s)) => read(request, *s, owner, prior, budget, each),
        (
            4,
            Input::Heights {
                binding,
                motion,
                heights,
            },
        ) => read(
            request,
            &RigidHeights {
                binding: *binding,
                motion: *motion,
                heights,
            },
            owner,
            prior,
            budget,
            each,
        ),
        (6, _) => Err(Refusal::local(
            2,
            owner,
            None,
            "tile source outside height registration",
        )),
        _ => unreachable!(),
    }
}
impl SourceKind for TileReceipt {
    type Store = TileObstacles;
    const TILES: bool = true;
    const HEIGHTS: bool = false;
    fn revise_input(
        input: &Input<'_>,
        owner: Entity,
        was: Option<&Self>,
        budget: &mut Budget,
        each: &mut dyn FnMut(Change),
    ) -> Result<(Self, bool), Refusal> {
        tiles(
            k::ps_open(1, input.tag(), was.is_some() as u32).unwrap(),
            input,
            owner,
            was,
            budget,
            each,
        )
    }
    fn settle_input(&self, input: &mut Input<'_>) {
        if k::ps_settle(1, input.tag()).unwrap() {
            let Input::Tiles { edits, .. } = input else {
                unreachable!()
            };
            edits.settle(self)
        }
    }
}
impl SourceKind for HeightReceipt {
    type Store = HeightObstacles;
    const TILES: bool = false;
    const HEIGHTS: bool = true;
    fn revise_input(
        input: &Input<'_>,
        owner: Entity,
        was: Option<&Self>,
        budget: &mut Budget,
        each: &mut dyn FnMut(Change),
    ) -> Result<(Self, bool), Refusal> {
        heights(
            k::ps_open(2, input.tag(), 2 * was.is_some() as u32).unwrap(),
            input,
            owner,
            was,
            budget,
            each,
        )
    }
    fn settle_input(&self, input: &mut Input<'_>) {
        if k::ps_settle(2, input.tag()).unwrap() {
            let Input::Heights { heights, .. } = input else {
                unreachable!()
            };
            heights.settle(self)
        }
    }
}
impl SourceKind for Receipt {
    type Store = Obstacles;
    const TILES: bool = true;
    const HEIGHTS: bool = true;
    fn revise_input(
        input: &Input<'_>,
        owner: Entity,
        was: Option<&Self>,
        budget: &mut Budget,
        each: &mut dyn FnMut(Change),
    ) -> Result<(Self, bool), Refusal> {
        let (old, t, h) = match was {
            Some(Self::Tiles { receipt }) => (1, Some(receipt), None),
            Some(Self::Heights { receipt }) => (2, None, Some(receipt)),
            None => (0, None, None),
        };
        let request = k::ps_open(3, input.tag(), old).unwrap();
        match request & 7 {
            1 | 3 => tiles(request, input, owner, t, budget, each)
                .map(|(receipt, b)| (Self::Tiles { receipt }, b)),
            2 | 4 => heights(request, input, owner, h, budget, each)
                .map(|(receipt, b)| (Self::Heights { receipt }, b)),
            _ => unreachable!(),
        }
    }
    fn settle_input(&self, input: &mut Input<'_>) {
        match self {
            Self::Tiles { receipt } => receipt.settle_input(input),
            Self::Heights { receipt } => receipt.settle_input(input),
        }
    }
}
