import Laser.Store
namespace Laser

-- @ref LLP 0001.002#82-parameter-passing — inout denotes the caller's place
-- @ref LLP 0001.002#10-errors-assertions-and-traps — failures abort the test instance
-- The Nat argument makes the interpreter total. Budget exhaustion is unknown,
-- never a language trap or a successful differential result.
private def booleanLeaves : Expr → Nat
  | .at _ e => booleanLeaves e
  | .binary .and a b | .binary .or a b => booleanLeaves a + booleanLeaves b
  | _ => 1

mutual
 def eval : Nat → Program → Expr → EvalM Value
  | 0, _, _ => throw (.unknown "evaluation depth exhausted")
  | fuel + 1, p, e => do
    tick
    match e with
    | .at site e => withSite (.some site) (eval fuel p e)
    | .old id => liftResult (((← get).olds.find? (·.1 == id)).map (·.2) |>.toExcept (.invalid "missing old snapshot"))
    | .nominal family selfId pred attempt arg => do
      let v ← eval fuel p arg
      let accepted ← withScope do
        bindValue selfId v
        match pred with
        | .none => pure true
        | .some e =>
          let (v, vs) ← observation fuel p e
          let accepted ← liftResult v.asBool
          if !accepted && !attempt then withSite e.site (throw (.checkedFailure .refinement vs))
          pure accepted
      if !accepted then
        if attempt then return Laser.none else withSite (pred.bind Expr.site) (throw (.trap .refinement))
      let wrapped := Value.record family [("inner", v)]
      return if attempt then Laser.some wrapped else wrapped
    | .resource family closeId layout fs =>
      let values ← evalFields fuel p fs
      let ordered ← liftResult (layout.mapM fun name =>
        (values.find? (·.1 == name)).toExcept (.invalid "missing resource field"))
      let id := (← get).resources.size
      modify fun s => { s with resources := s.resources.push { fields := .record family ordered, closeId := closeId }, resourceTrace := s.resourceTrace ++ [("open", id)] }
      return .resource id
    | .close e => closeResource fuel p (← eval fuel p e)
    | .cleanup ids es => withScope do
      let result ← try pure (Except.ok (← evalBlock fuel p es)) catch e => pure (.error e)
      let fatal := match result with
        -- Failed assertions are traps too (LLP 0001.002 §10); model exhaustion
        -- cannot authorize more application code or replace unknown evidence.
        | .error (.checkedFailure _ _) | .error (.trap _) | .error (.failed _) | .error (.unknown _) | .error (.invalid _) => true
        | _ => false
      if !fatal then
        for id in ids.reverse do
          if let .some (_, place) := (← get).env.find? (·.1 == id) then
            let value ← readPlace place
            let answer ← closeResource fuel p value
            if let .variant "Result" 1 _ _ := answer then throw (.trap .resourceUnclosed)
      liftResult result
    | .lit l => liftResult (literal l)
    | .var id => readPlace (← lookup id)
    | .tuple es => return .tuple (← evalItems fuel p es)
    | .list es => return .list (← evalItems fuel p es)
    | .variant fam tag name es => return .variant fam tag name (← evalItems fuel p es)
    | .record family layout fs =>
      let values ← evalFields fuel p fs
      let ordered ← liftResult (layout.mapM fun name =>
        (values.find? (·.1 == name)).toExcept (.invalid "missing record field"))
      return .record family ordered
    | .field base name =>
      if base.rooted then readPlace (← evalPlace fuel p (.field base name))
      else
        match ← eval fuel p base with
        | .record _ fs =>
          return (← liftResult ((fs.find? (·.1 == name)).toExcept (.invalid "missing field"))).2
        | _ => throw (.invalid "field of nonrecord")
    | .index a i =>
      -- Pilot resolves the base place, evaluates the index, then reads it.
      -- A temporary base is evaluated once before the index instead.
      if a.rooted then readPlace (← evalPlace fuel p (.index a i))
      else
        let v ← eval fuel p a
        let n ← liftResult (← eval fuel p i).asNat
        liftResult (atIndices v [n])
    | .neg e =>
      match ← eval fuel p e with
      | .f64 b => return .f64 (Binary64.neg b)
      | .int k n => liftResult (checked k (-n))
      | _ => throw (.invalid "negation")
    | .not e => return .bool (!(← liftResult (← eval fuel p e).asBool))
    | .binary .and a b =>
      if ← liftResult (← eval fuel p a).asBool then eval fuel p b else pure (.bool false)
    | .binary .or a b =>
      if ← liftResult (← eval fuel p a).asBool then pure (.bool true) else eval fuel p b
    | .binary op a b =>
      let x ← eval fuel p a
      let y ← eval fuel p b
      liftResult (binary op x y)
    | .toFloat e =>
      match ← eval fuel p e with
      | .int _ n => return .f64 (Binary64.encode (n < 0) n.natAbs 1)
      | .f64 b => return .f64 b
      | _ => throw (.invalid "float cast")
    | .cast k e =>
      match ← eval fuel p e with
      | .int _ n => liftResult (checked k n)
      | _ => throw (.invalid "cast")
    | .range a b inc =>
      let x ← eval fuel p a
      let y ← eval fuel p b
      match x, y with
      | .int k lo, .int _ hi => return .range k lo hi inc
      | _, _ => throw (.invalid "range")
    | .block es => withScope (evalBlock fuel p es)
    | .bind pat e =>
      let v ← eval fuel p e
      let bs ← liftResult ((bindings pat v).toExcept (.invalid "binding pattern"))
      install bs
      return .unit
    | .assign target op e =>
      let place ← withSite target.site (evalPlace fuel p target)
      withSite target.site (checkWrite place false)
      let before ← withSite target.site (readPlace place)
      let v ← eval fuel p e
      let v ← match op with | .none => pure v | .some o => liftResult (binary o before v)
      withSite target.site (writePlace place v false)
      return .unit
    | .assert cond message => withSite cond.site do
      let (v, values) ← observation fuel p cond
      if ← liftResult v.asBool then return .unit
      if let .some m := message then let _ ← eval fuel p m; pure ()
      modify fun s => { s with assertionResources := .some s.resources }
      throw (.failed values)
    | .ifE cond yes no =>
      if ← liftResult (← eval fuel p cond).asBool then eval fuel p yes else eval fuel p no
    | .matchE e arms => evalArms fuel p (← eval fuel p e) arms
    | .breakTo label e => throw (.breakTo label (← eval fuel p e))
    | .continueTo label => throw (.continueTo label)
    | .whileSpec label inv measure cond body => do
      invariants fuel p inv
      evalWhileSpec fuel p label inv measure cond body .none
    | .loopAt label body => evalWhileSpec fuel p (Option.some label) [] Option.none (.lit (.bool true)) body Option.none
    | .forSpec label inv measure pat iter body => do
      let (v, place?) ← if iter.rooted then do
          let place ← evalPlace fuel p iter
          pure (← readPlace place, Option.some place)
        else do pure (← eval fuel p iter, Option.none)
      let oldLoans := (← get).loans
      if let .some place := place? then
        modify fun s => { s with loans := ⟨place, s.owner, true, false⟩ :: s.loans }
      let result ← try
        match v with
        | .list vs => pure (Except.ok (← evalForSpec fuel p label inv measure pat body vs Option.none))
        | .bytes bs => pure (Except.ok (← evalForSpec fuel p label inv measure pat body (bs.map (fun b => .int .u8 (Int.ofNat b))) Option.none))
        | .range k lo hi inc => pure (Except.ok (← evalRangeSpec fuel p label inv measure pat body k lo hi inc Option.none))
        | _ => throw (.invalid "iterable")
        catch e => pure (.error e)
      modify fun s => { s with loans := oldLoans }
      liftResult result
    | .whileE cond body => evalWhile fuel p cond body
    | .loop body => evalWhile fuel p (.lit (.bool true)) body
    | .forE pat iter body =>
      let (v, place?) ← if iter.rooted then do
          let place ← evalPlace fuel p iter
          pure (← readPlace place, Option.some place)
        else do pure (← eval fuel p iter, Option.none)
      let oldLoans := (← get).loans
      -- Reuse the evaluated place: index expressions may have effects.
      if let .some place := place? then
        modify fun s => { s with loans := ⟨place, s.owner, true, false⟩ :: s.loans }
      try
        let result ← match v with
          | .list vs => evalFor fuel p pat body vs
          | .bytes bs => evalFor fuel p pat body (bs.map (fun b => .int .u8 (Int.ofNat b)))
          | .range k lo hi inc => evalRange fuel p pat body k lo hi inc
          | _ => throw (.invalid "iterable")
        modify fun s => { s with loans := oldLoans }
        return result
      catch e =>
        modify fun s => { s with loans := oldLoans }
        throw e
    | .ret e => throw (.ret (← eval fuel p e))
    | .breakE e => throw (.breakE (← eval fuel p e))
    | .continueE => throw .continueE
    | .tryE e =>
      match ← eval fuel p e with
      | .variant "Option" 1 _ [v] | .variant "Result" 0 _ [v] => return v
      | v@(.variant "Option" 0 _ _) | v@(.variant "Result" 1 _ _) => throw (.ret v)
      | _ => throw (.invalid "try family")
    | .call id args =>
      let f ← liftResult ((p.functions.find? (·.id == id)).toExcept (.invalid "missing function"))
      let s ← get
      if s.depth ≥ 128 then throw (.unknown "function frame budget exhausted")
      let owner := s.nextOwner
      modify fun s => { s with nextOwner := owner + 1 }
      let params ← try prepare fuel p owner f.params args
        catch e => do
          modify fun state => { state with loans := s.loans }
          throw e
      modify fun s => { s with env := params, owner := owner, depth := s.depth + 1 }
      let result ← try pure (Except.ok (← contracted fuel p f)) catch e => pure (.error e)
      modify fun state => { state with env := s.env, owner := s.owner, loans := s.loans, depth := s.depth, olds := s.olds, cells := state.cells.extract 0 s.cells.size }
      match result with
      | .ok v | .error (.ret v) => return v
      | .error e => throw e
    | .builtin name (receiver :: args) =>
      if name != "list.push" && name != "list.extend" && name != "list.pop" then
        liftResult (primitive name (← evalItems fuel p (receiver :: args)))
      else do
        let place ← evalPlace fuel p receiver
        checkWrite place true
        -- @ref LLP 0001.002#15-determinism — validate the receiver before evaluating arguments
        match ← readPlace place with
        | .list _ => pure ()
        | _ => throw (.invalid "list mutation receiver")
        let oldLoans := (← get).loans
        let owner := (← get).nextOwner
        modify fun s => { s with nextOwner := owner + 1, loans := ⟨place, owner, false, true⟩ :: s.loans }
        let vs ← try evalItems fuel p args
          catch e => do
            modify fun s => { s with loans := oldLoans }
            throw e
        modify fun s => { s with loans := oldLoans }
        match ← readPlace place with
        | .list xs =>
          match name, vs with
          | "list.push", [v] => writePlace place (.list (xs ++ [v])) true; return .unit
          | "list.extend", [.list ys] => writePlace place (.list (xs ++ ys)) true; return .unit
          | "list.pop", [] =>
            writePlace place (.list (xs.take (xs.length - 1))) true
            return xs.getLast?.map Laser.some |>.getD Laser.none
          | _, _ => throw (.invalid "list mutation arguments")
        | _ => throw (.invalid "list mutation receiver")
    | .builtin name args => liftResult (primitive name (← evalItems fuel p args))

 -- @ref LLP 0001.002#12-tests-contracts-and-examples — entry guards precede snapshots; only completed exits check ensures
 def contracted : Nat → Program → Function → EvalM Value
   | 0, _, _ => throw (.unknown "contract depth exhausted")
   | fuel + 1, p, f => do
     for clause in f.requires do
       let (v, vs) ← observation fuel p clause
       if !(← liftResult v.asBool) then withSite clause.site (throw (.checkedFailure .contract vs))
     let oldMeasures := (← get).measures
     if let Option.some e := f.decreases then
       let previous := (oldMeasures.find? (·.1 == f.id)).map (·.2)
       let n ← measureValue fuel p e previous
       modify fun s => { s with measures := (f.id, n) :: oldMeasures }
     let result ← try
       let mut snapshots := []
       for (id, e) in f.olds do
         snapshots := (id, ← eval fuel p e) :: snapshots
       modify fun s => { s with olds := snapshots }
       let v ← try eval fuel p f.body catch e => match e with
         | .ret v => pure v
         | e => throw e
       if !f.ensures.isEmpty then bindValue f.resultId v
       for clause in f.ensures do
         let (v, vs) ← observation fuel p clause
         if !(← liftResult v.asBool) then withSite clause.site (throw (.checkedFailure .contract vs))
       pure (Except.ok v)
       catch e => pure (.error e)
     modify fun s => { s with measures := oldMeasures }
     liftResult result

 -- @ref LLP 0001.002#88-resources — successful close is logical and once; refusal retains responsibility
 def closeResource : Nat → Program → Value → EvalM Value
   | 0, _, _ => throw (.unknown "close depth exhausted")
   | fuel + 1, p, .resource id => do
     tick
     let r ← liftResult (((← get).resources[id]?).toExcept (.invalid "missing resource"))
     let s ← get
     if s.depth ≥ 128 then throw (.unknown "function frame budget exhausted")
     modify fun s => { s with depth := s.depth + 1 }
     let result ← try
       if r.closed then pure (Except.ok .unit)
       else do
         checkWrite ⟨id, [], true⟩ true
         let f ← liftResult ((p.functions.find? (·.id == r.closeId)).toExcept (.invalid "missing close method"))
         let selfId ← liftResult (f.params.head?.map (·.1) |>.toExcept (.invalid "missing close self"))
         modify fun s => { s with env := [] }
         bindValue selfId (.resource id)
         pure (Except.ok (← contracted fuel p f))
       catch e => pure (.error e)
     modify fun state => { state with env := s.env, depth := s.depth, olds := s.olds, cells := state.cells.extract 0 s.cells.size }
     let v ← liftResult result
     if r.closed then return v
     if let .variant "Result" 1 _ _ := v then return v
     modify fun s => { s with resources := s.resources.modify id (fun r => { r with closed := true }), resourceTrace := s.resourceTrace ++ [("close", id)] }
     return v
   | _, _, _ => throw (.invalid "close nonresource")

 -- @ref LLP 0007#specification-surface--2026-10-23 — P60 evaluates each clause once, capturing strict operands
 def observation : Nat → Program → Expr → EvalM (Value × List Value)
  | 0, _, _ => throw (.unknown "clause depth exhausted")
  | fuel + 1, p, e => do
    match e with
    | .at site e => withSite (.some site) (observation fuel p e)
    | .binary op a b =>
      if op == .and || op == .or then
        let (v, indices) ← booleanObservation fuel p e 0
        modify fun s => { s with failingConjunct := indices.getLast?, falseConjuncts := indices }
        return (v, [v])
      else
        let x ← eval fuel p a
        let y ← eval fuel p b
        let v ← liftResult (binary op x y)
        modify fun s => { s with failingConjunct := .none, falseConjuncts := [] }
        return (v, [x, y])
    | _ =>
      let v ← eval fuel p e
      modify fun s => { s with failingConjunct := .none, falseConjuncts := [] }
      return (v, [v])

 -- Evidence follows short circuit evaluation, but indices include skipped leaves.
 def booleanObservation : Nat → Program → Expr → Nat → EvalM (Value × List Nat)
  | 0, _, _, _ => throw (.unknown "boolean observation depth exhausted")
  | fuel + 1, p, e, index => do
    match e with
    | .at site e => withSite (.some site) (booleanObservation fuel p e index)
    | .binary .and a b =>
      let (v, failure) ← booleanObservation fuel p a index
      if !(← liftResult v.asBool) then return (v, failure)
      let (v, failures) ← booleanObservation fuel p b (index + booleanLeaves a)
      return (v, failure ++ failures)
    | .binary .or a b =>
      let (v, failure) ← booleanObservation fuel p a index
      if ← liftResult v.asBool then return (v, failure)
      let (v, failures) ← booleanObservation fuel p b (index + booleanLeaves a)
      return (v, failure ++ failures)
    | _ =>
      let v ← eval fuel p e
      return (v, if ← liftResult v.asBool then [] else [index])

 def invariants : Nat → Program → List Expr → EvalM Unit
  | 0, _, _ => throw (.unknown "invariant depth exhausted")
  | fuel + 1, p, es => do
    for e in es do
      let (v, vs) ← observation fuel p e
      if !(← liftResult v.asBool) then withSite e.site (throw (.checkedFailure .invariant vs))

 def measureValue : Nat → Program → Expr → Option Int → EvalM Int
  | 0, _, _, _ => throw (.unknown "measure depth exhausted")
  | fuel + 1, p, e, previous => do
    let (v, vs) ← observation fuel p e
    match v with
    | .int _ n =>
      if n < 0 || previous.any (n ≥ ·) then withSite e.site (throw (.checkedFailure .decreases vs))
      return n
    | _ => throw (.invalid "integer measure")

 def checkedBody : Nat → Program → List Expr → Expr → EvalM (Except Outcome Value)
  | 0, _, _, _ => throw (.unknown "body depth exhausted")
  | fuel + 1, p, inv, body => do
    let result ← try pure (Except.ok (← eval fuel p body)) catch e => pure (.error e)
    if iterationExit result then invariants fuel p inv
    return result

 def evalWhileSpec : Nat → Program → Option String → List Expr → Option Expr → Expr → Expr → Option Int → EvalM Value
  | 0, _, _, _, _, _, _, _ => throw (.unknown "loop fuel exhausted")
  | fuel + 1, p, label, inv, measure, cond, body, previous => do
    let result ← try pure (Except.ok (← eval fuel p cond)) catch e => pure (.error e)
    if iterationExit result && (match result with | .ok _ => false | _ => true) then invariants fuel p inv
    match result with
    | .error (.breakTo _ _) | .error (.continueTo _) =>
      match ← routeLoop label result with
      | Option.some v => return v
      | Option.none => return ← evalWhileSpec fuel p label inv measure cond body previous
    | _ => pure ()
    if !(← liftResult (← liftResult result).asBool) then return .unit
    let next ← match measure with
      | Option.none => pure previous
      | Option.some e => do pure (Option.some (← measureValue fuel p e previous))
    match ← routeLoop label (← checkedBody fuel p inv body) with
    | Option.some v => return v
    | Option.none => evalWhileSpec fuel p label inv measure cond body next

 def boundIteration : Nat → Program → Option String → List Expr → Option Expr → Pattern → Expr → Value → Option Int → EvalM (Option Value × Option Int)
  | 0, _, _, _, _, _, _, _, _ => throw (.unknown "iteration depth exhausted")
  | fuel + 1, p, label, inv, measure, pat, body, v, previous => withScope do
    install (← liftResult ((bindings pat v).toExcept (.invalid "iteration pattern")))
    invariants fuel p inv
    let next ← match measure with
      | Option.none => pure previous
      | Option.some e => do pure (Option.some (← measureValue fuel p e previous))
    return (← routeLoop label (← checkedBody fuel p inv body), next)

 def evalForSpec : Nat → Program → Option String → List Expr → Option Expr → Pattern → Expr → List Value → Option Int → EvalM Value
  | 0, _, _, _, _, _, _, _, _ => throw (.unknown "for fuel exhausted")
  | _ + 1, _, _, _, _, _, _, [], _ => pure .unit
  | fuel + 1, p, label, inv, measure, pat, body, v :: vs, previous => do
    let (exit, next) ← boundIteration fuel p label inv measure pat body v previous
    match exit with
    | Option.some v => return v
    | Option.none => evalForSpec fuel p label inv measure pat body vs next

 def evalRangeSpec : Nat → Program → Option String → List Expr → Option Expr → Pattern → Expr → IntKind → Int → Int → Bool → Option Int → EvalM Value
  | 0, _, _, _, _, _, _, _, _, _, _, _ => throw (.unknown "range fuel exhausted")
  | fuel + 1, p, label, inv, measure, pat, body, k, lo, hi, inc, previous => do
    if lo > hi || (!inc && lo == hi) then return .unit
    let (exit, next) ← boundIteration fuel p label inv measure pat body (.int k lo) previous
    match exit with
    | Option.some v => return v
    | Option.none => if lo == hi then return .unit else evalRangeSpec fuel p label inv measure pat body k (lo + 1) hi inc next

 def evalItems : Nat → Program → List Expr → EvalM (List Value)
  | 0, _, _ => throw (.unknown "expression list depth exhausted")
  | _ + 1, _, [] => pure []
  | fuel + 1, p, e :: es => do
    let v ← eval fuel p e
    return v :: (← evalItems fuel p es)

 def evalFields : Nat → Program → List (String × Expr) → EvalM (List (String × Value))
  | 0, _, _ => throw (.unknown "record field depth exhausted")
  | _ + 1, _, [] => pure []
  | fuel + 1, p, (name, e) :: es => do
    let v ← eval fuel p e
    return (name, v) :: (← evalFields fuel p es)

 def evalBlock : Nat → Program → List Expr → EvalM Value
  | 0, _, _ => throw (.unknown "block depth exhausted")
  | _ + 1, _, [] => pure .unit
  | fuel + 1, p, [e] => eval fuel p e
  | fuel + 1, p, e :: es => do let _ ← eval fuel p e; evalBlock fuel p es

 def evalPlace : Nat → Program → Expr → EvalM Place
  | 0, _, _ => throw (.unknown "place depth exhausted")
  | fuel + 1, p, .at _ e => evalPlace fuel p e
  | _ + 1, _, .var id => lookup id
  | fuel + 1, p, .index base index => do
    let place ← evalPlace fuel p base
    checkIndexBase place
    let i ← liftResult (← eval fuel p index).asNat
    checkIndexBase place
    return { place with indices := place.indices ++ [i] }
  | fuel + 1, p, .field base name => do
    fieldPlace (← evalPlace fuel p base) name
  | _, _, _ => throw (.invalid "not a place")

 def prepare : Nat → Program → Nat → List (Nat × Bool × Bool) → List Expr → EvalM (List (Nat × Place))
  | 0, _, _, _, _ => throw (.unknown "argument depth exhausted")
  | _ + 1, _, _, [], [] => pure []
  | fuel + 1, p, owner, (id, inout, borrowed) :: ps, arg :: args => do
    let place ← if inout then do
      let (place, v) ← withSite arg.site do
        let place ← evalPlace fuel p arg
        let v ← readPlace place
        pure (place, v)
      checkWrite place true
      let loan := reservation place v
      checkWrite loan true
      -- Argument reads precede establishing the callee's reservation. A read
      -- failure names the argument; reservation failure names the call.
      modify fun s => { s with loans := ⟨loan, owner, false, true⟩ :: s.loans.map (fun l =>
        if l.owner == s.owner && overlaps l.place loan then { l with owner := owner } else l) }
      pure place
    else if borrowed then
      if arg.rooted then do
        let (place, v) ← withSite arg.site do
          let place ← evalPlace fuel p arg
          let v ← readPlace place
          pure (place, v)
        modify fun s => { s with loans := ⟨reservation place v, owner, false, false⟩ :: s.loans }
        allocate v
      else allocate (← eval fuel p arg)
    else allocate (← eval fuel p arg)
    return (id, place) :: (← prepare fuel p owner ps args)
  | _, _, _, _, _ => throw (.invalid "arity")

 def evalArms : Nat → Program → Value → List (Pattern × Option Expr × Expr) → EvalM Value
  | 0, _, _, _ => throw (.unknown "match depth exhausted")
  | _ + 1, _, _, [] => throw (.invalid "nonexhaustive match")
  | fuel + 1, p, v, (pat, guard, body) :: rest =>
    match bindings pat v with
    | .none => evalArms fuel p v rest
    | .some bs => do
      let answer ← withScope do
        install bs
        let take ← match guard with
          | .none => pure true
          | .some e => liftResult (← eval fuel p e).asBool
        if take then return Option.some (← eval fuel p body) else return Option.none
      match answer with
      | .some v => return v
      | .none => evalArms fuel p v rest

 def iteration : Nat → Program → Pattern → Expr → Value → EvalM (Option Value)
  | 0, _, _, _, _ => throw (.unknown "iteration depth exhausted")
  | fuel + 1, p, pat, body, v => withScope do
    let bs ← liftResult ((bindings pat v).toExcept (.invalid "iteration pattern"))
    install bs
    try
      let _ ← eval fuel p body
      return .none
    catch e => match e with
      | .continueE => return .none
      | .breakE v => return .some v
      | e => throw e

 def evalWhile : Nat → Program → Expr → Expr → EvalM Value
  | 0, _, _, _ => throw (.unknown "loop fuel exhausted")
  | fuel + 1, p, cond, body => do
    if !(← liftResult (← eval fuel p cond).asBool) then return .unit
    match ← iteration fuel p .wild body .unit with
    | .some v => return v
    | .none => evalWhile fuel p cond body

 def evalFor : Nat → Program → Pattern → Expr → List Value → EvalM Value
  | 0, _, _, _, _ => throw (.unknown "for fuel exhausted")
  | _ + 1, _, _, _, [] => pure .unit
  | fuel + 1, p, pat, body, v :: vs => do
    match ← iteration fuel p pat body v with
    | .some v => return v
    | .none => evalFor fuel p pat body vs

 def evalRange : Nat → Program → Pattern → Expr → IntKind → Int → Int → Bool → EvalM Value
  | 0, _, _, _, _, _, _, _ => throw (.unknown "range fuel exhausted")
  | fuel + 1, p, pat, body, k, lo, hi, inc => do
    if lo > hi || (!inc && lo == hi) then return .unit
    match ← iteration fuel p pat body (.int k lo) with
    | .some v => return v
    | .none => if lo == hi then return .unit else evalRange fuel p pat body k (lo + 1) hi inc
end
end Laser
