import S4Shape.V2.Scan.Code

/-!
[inferred] Structural certificates do not inspect formatted-expression equality.
This seals the two outer constructor facts even while the comparison-dependent
expression and local-list certificates remain explicit rows.
-- @ref LLP 0002.003#118-s4-the-route — certify the concrete transformed scan without whole-function normalization.
-/
namespace S4Shape.V2.ScanProgress
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000

def Spine (stmt : Stmt) : Prop :=
  ∃ init prep condition annotation body,
    stmt = .seq init (.seq (.while prep condition annotation body) ret)

private theorem subst_lit (env : Rewrite.Env) (v : Value) : Rewrite.subst env (.lit v) = .lit v := by
  simp [Rewrite.subst]

private theorem prune_spine (live : List Name) (h : Spine stmt) : Spine (Rewrite.prune live stmt) := by
  obtain ⟨i,p,c,a,b,rfl⟩ := h
  exact ⟨_,_,_,_,_,rfl⟩

private theorem map_spine (env : Rewrite.Env) (h : Spine stmt) :
    Spine (Rewrite.mapStmt id id (Rewrite.subst env) stmt) := by
  obtain ⟨i,p,c,a,b,rfl⟩ := h
  dsimp only [Rewrite.mapStmt,ret,List.map]
  simp only [subst_lit]
  exact ⟨_,_,_,_,_,rfl⟩

private theorem forward_while (taken : List Name) (env : Rewrite.Env) (p b : Stmt) (c : Expr) (a : LoopAnn) :
    ∃ p' c' b', (Rewrite.forwardIR taken (.while p c a b) env).1 = .while p' c' a b' ∧
      (Rewrite.forwardIR taken (.while p c a b) env).2 = [] := by
  obtain ⟨p',env',hp⟩ : ∃ p' env', Rewrite.forwardIR taken p [] = (p',env') :=
    ⟨_,_,rfl⟩
  simp only [Rewrite.forwardIR,hp]
  exact ⟨_,_,_,rfl,trivial⟩

private theorem forward_spine (taken : List Name) (env : Rewrite.Env) (h : Spine stmt) :
    Spine (Rewrite.forwardIR taken stmt env).1 := by
  obtain ⟨i,p,c,a,b,rfl⟩ := h
  obtain ⟨i',env',hi⟩ : ∃ i' env', Rewrite.forwardIR taken i env = (i',env') := ⟨_,_,rfl⟩
  obtain ⟨p',c',b',hw,he⟩ := forward_while taken env' p b c a
  simp only [Rewrite.forwardIR,hi] at hw he ⊢
  dsimp only [ret,Rewrite.forwardIR,Rewrite.mapStmt,List.map]
  simp only [subst_lit]
  exact ⟨_,_,_,_,_,rfl⟩

private theorem collapse_while (types : List Local) (p b : Stmt) (c : Expr) (a : LoopAnn) :
    ∃ p' c' b', Rewrite.collapse types (.while p c a b) = .while p' c' a b' := by
  simp only [Rewrite.collapse]
  split
  · split <;> exact ⟨_,_,_,rfl⟩
  · exact ⟨_,_,_,rfl⟩

private theorem collapse_spine (types : List Local) (h : Spine stmt) : Spine (Rewrite.collapse types stmt) := by
  obtain ⟨i,p,c,a,b,rfl⟩ := h
  obtain ⟨p',c',b',hw⟩ := collapse_while types p b c a
  change Spine (.seq (Rewrite.collapse types i) (.seq (Rewrite.collapse types (.while p c a b)) ret))
  rw [hw]
  exact ⟨_,_,_,_,_,rfl⟩

private theorem compact_spine (fn : Function) (h : Spine fn.body) : Spine (Rewrite.compact fn).body := by
  simp only [Rewrite.compact,Std.Legacy.Range.forIn_eq_forIn_range',List.forIn_pure_yield_eq_foldl]
  suffices ∀ (xs : List Nat) (stmt : Stmt), Spine stmt → Spine
      (xs.foldl (fun b _ => Rewrite.prune (Rewrite.reads b ++
        fn.params.flatMap (fun p => match p with | .value n => [n] | .inout ns => ns | _ => [])) b) stmt) by
    exact this _ _ h
  intro xs
  induction xs with
  | nil => exact fun _ h => h
  | cons x xs ih => exact fun stmt h => ih _ (prune_spine _ h)

private theorem scanLocals_spine (fn : Function) (h : Spine fn.body) : Spine (Rewrite.scanLocals fn).body := by
  unfold Rewrite.scanLocals
  apply compact_spine
  apply forward_spine
  apply compact_spine
  apply collapse_spine
  apply forward_spine
  apply prune_spine
  exact map_spine _ h

theorem scan_spine : Spine shapeScan.body := by
  apply scanLocals_spine
  apply scanLocals_spine
  refine ⟨Scan.initialization,Scan.prep,Scan.condition,Scan.annotation,Scan.body,?_⟩
  have zero32 : u32 0 = .bits .w32 0 := by decide
  simpa only [Scan.outer,ret,zero32] using Scan.body_shape

theorem body_shape : shapeScan.body = .seq initialization (.seq outer ret) := by
  obtain ⟨i,p,c,a,b,hs⟩ := scan_spine
  simp only [initialization,outer,hs]

theorem outer_shape : outer = .while prep condition annotation body := by
  obtain ⟨i,p,c,a,b,hs⟩ := scan_spine
  simp only [outer,prep,condition,annotation,body,hs]

/-- Annotation projection ignores the surrounding expression preparation. -/
private def outerAnn : Stmt → Option LoopAnn
  | .seq _ (.seq (.while _ _ a _) _) => some a | _ => none

private def mapAnn (env : Rewrite.Env) (a : LoopAnn) : LoopAnn :=
  let clause := fun c : Clause => {c with proposition := Rewrite.subst env c.proposition}
  ⟨a.name,a.invariants.map clause,Rewrite.subst env a.rank,a.site,
    a.rankChecks.map clause,a.extraRanks.map clause,a.iterationInvariants.map clause⟩

private theorem prune_annotation (live : List Name) (h : Spine stmt) :
    outerAnn (Rewrite.prune live stmt) = outerAnn stmt := by
  obtain ⟨i,p,c,a,b,rfl⟩ := h
  rfl

private theorem map_annotation (env : Rewrite.Env) (h : Spine stmt) :
    outerAnn (Rewrite.mapStmt id id (Rewrite.subst env) stmt) = (outerAnn stmt).map (mapAnn env) := by
  obtain ⟨i,p,c,a,b,rfl⟩ := h
  rfl

private theorem forward_annotation (taken : List Name) (env : Rewrite.Env) (h : Spine stmt) :
    outerAnn (Rewrite.forwardIR taken stmt env).1 = outerAnn stmt := by
  obtain ⟨i,p,c,a,b,rfl⟩ := h
  obtain ⟨i',env',hi⟩ : ∃ i' env', Rewrite.forwardIR taken i env = (i',env') := ⟨_,_,rfl⟩
  simp only [Rewrite.forwardIR,hi,outerAnn]

private theorem collapse_annotation (types : List Local) (h : Spine stmt) :
    outerAnn (Rewrite.collapse types stmt) = outerAnn stmt := by
  obtain ⟨i,p,c,a,b,rfl⟩ := h
  obtain ⟨p',c',b',hw⟩ := collapse_while types p b c a
  change outerAnn (.seq (Rewrite.collapse types i) (.seq (Rewrite.collapse types (.while p c a b)) ret)) = some a
  rw [hw]
  rfl

private theorem compact_annotation (fn : Function) (h : Spine fn.body) :
    outerAnn (Rewrite.compact fn).body = outerAnn fn.body := by
  simp only [Rewrite.compact,Std.Legacy.Range.forIn_eq_forIn_range',List.forIn_pure_yield_eq_foldl]
  suffices ∀ (xs : List Nat) (stmt : Stmt), Spine stmt → outerAnn
      (xs.foldl (fun b _ => Rewrite.prune (Rewrite.reads b ++
        fn.params.flatMap (fun p => match p with | .value n => [n] | .inout ns => ns | _ => [])) b) stmt) = outerAnn stmt by
    exact this _ _ h
  intro xs
  induction xs with
  | nil => exact fun _ _ => rfl
  | cons x xs ih =>
    intro stmt h
    exact (ih _ (prune_spine _ h)).trans (prune_annotation _ h)

private def DollarEnv (env : Rewrite.Env) : Prop := ∀ pair ∈ env, pair.1.startsWith "$" = true

private def constantsFor (fn : Function) : Rewrite.Env :=
  (Rewrite.literalDefs fn.body []).filterMap fun (n, vs) =>
    if n.startsWith "$" && !(Validator.Lower.FragmentV1.addressTaken fn.body).contains n then
      match vs with | [some v] => some (n, Expr.lit v) | _ => none
    else none

private theorem constants_dollar (fn : Function) : DollarEnv (constantsFor fn) := by
  intro pair mem
  obtain ⟨⟨n,vs⟩,_,eq⟩ := List.mem_filterMap.mp mem
  dsimp only at eq
  split at eq
  next accepted =>
    split at eq
    next v valEq =>
      cases eq
      simp only [Bool.and_eq_true] at accepted
      exact accepted.1
    next => contradiction
  next => contradiction

private theorem lookup_nondollar (env : Rewrite.Env) (h : DollarEnv env) (name : String)
    (hn : name.startsWith "$" = false) : env.lookup name = none := by
  induction env with
  | nil => rfl
  | cons pair env ih =>
    have different : pair.1 ≠ name := by
      intro same
      have := h pair (by simp)
      simp_all
    rcases pair with ⟨key,value⟩
    simp only [List.lookup_cons,show (name == key) = false from beq_eq_false_iff_ne.mpr (Ne.symm different)]
    exact ih (fun p hp => h p (by simp [hp]))

private theorem cursor_nondollar : "i@1393".startsWith "$" = false := by
  apply String.startsWith_string_eq_false_iff.mpr
  rintro ⟨t,h⟩
  have := congrArg List.head? h
  simp at this

private theorem end_nondollar : "end@1289".startsWith "$" = false := by
  apply String.startsWith_string_eq_false_iff.mpr
  rintro ⟨t,h⟩
  have := congrArg List.head? h
  simp at this

private theorem map_frozen_annotation (env : Rewrite.Env) (h : DollarEnv env) :
    mapAnn env Scan.annotation = expectedAnnotation := by
  have hi := lookup_nondollar env h "i@1393" cursor_nondollar
  have he := lookup_nondollar env h "end@1289" end_nondollar
  simp [mapAnn,Scan.annotation,Scan.outer,LaserFragment.fn_934,expectedAnnotation,Rewrite.subst,hi,he]

private theorem map_expected_annotation (env : Rewrite.Env) (h : DollarEnv env) :
    mapAnn env expectedAnnotation = expectedAnnotation := by
  have hi := lookup_nondollar env h "i@1393" cursor_nondollar
  have he := lookup_nondollar env h "end@1289" end_nondollar
  simp [mapAnn,expectedAnnotation,Rewrite.subst,hi,he]

private theorem scanLocals_annotation (fn : Function) (h : Spine fn.body) (a : LoopAnn)
    (ann : outerAnn fn.body = some a)
    (stable : ∀ env, DollarEnv env → mapAnn env a = expectedAnnotation) :
    outerAnn (Rewrite.scanLocals fn).body = some expectedAnnotation := by
  let taken := Validator.Lower.FragmentV1.addressTaken fn.body
  let constants := constantsFor fn
  let mapped := Rewrite.mapStmt id id (Rewrite.subst constants) fn.body
  let pruned := Rewrite.prune ((Rewrite.reads mapped ++ Rewrite.writes mapped).filter
    (fun n => !(constants.lookup n).isSome)) mapped
  let forwarded := (Rewrite.forwardIR taken pruned []).1
  let collapsed := Rewrite.collapse fn.locals forwarded
  let first := Rewrite.compact {fn with body := collapsed}
  have mappedSpine : Spine mapped := map_spine constants h
  have prunedSpine : Spine pruned := prune_spine _ mappedSpine
  have forwardedSpine : Spine forwarded := forward_spine _ _ prunedSpine
  have collapsedSpine : Spine collapsed := collapse_spine _ forwardedSpine
  have firstSpine : Spine first.body := compact_spine _ collapsedSpine
  change outerAnn (Rewrite.compact {first with body := (Rewrite.forwardIR taken first.body []).1}).body = _
  rw [compact_annotation _ (forward_spine _ _ firstSpine),forward_annotation _ _ firstSpine]
  rw [compact_annotation _ collapsedSpine,collapse_annotation _ forwardedSpine,
    forward_annotation _ _ prunedSpine,prune_annotation _ mappedSpine,map_annotation _ h,
    ann,Option.map_some,stable constants (constants_dollar fn)]

theorem annotation_eq : annotation = expectedAnnotation := by
  have sourceSpine : Spine LaserFragment.fn_934.body := by
    refine ⟨Scan.initialization,Scan.prep,Scan.condition,Scan.annotation,Scan.body,?_⟩
    have zero32 : u32 0 = .bits .w32 0 := by decide
    simpa only [Scan.outer,ret,zero32] using Scan.body_shape
  have sourceAnn : outerAnn LaserFragment.fn_934.body = some Scan.annotation := rfl
  have first := scanLocals_annotation _ sourceSpine _ sourceAnn map_frozen_annotation
  have second := scanLocals_annotation _ (scanLocals_spine _ sourceSpine) _ first map_expected_annotation
  change outerAnn shapeScan.body = some expectedAnnotation at second
  rw [body_shape,outer_shape] at second
  exact Option.some.inj second

private theorem cursor_read (h : Spine stmt) (ann : outerAnn stmt = some expectedAnnotation) :
    "i@1393" ∈ Rewrite.reads stmt := by
  obtain ⟨i,p,c,a,b,hs⟩ := h
  rw [hs] at ann ⊢
  have same : a = expectedAnnotation := Option.some.inj ann
  subst a
  simp [Rewrite.reads,Rewrite.exprNames,expectedAnnotation]

private theorem find_filter_names (locals : List Local) (needed : List Name) (name : Name)
    (member : name ∈ needed) :
    (locals.filter (fun d => needed.contains d.name)).find? (·.name == name) =
      locals.find? (·.name == name) := by
  rw [List.find?_filter]
  congr 1
  funext d
  by_cases same : d.name = name
  · simp [same,member]
  · simp [same]

private theorem compact_cursor (fn : Function) (h : Spine fn.body)
    (ann : outerAnn fn.body = some expectedAnnotation) :
    (Rewrite.compact fn).locals.find? (·.name == "i@1393") = fn.locals.find? (·.name == "i@1393") := by
  have member := cursor_read (compact_spine fn h) ((compact_annotation fn h).trans ann)
  simp only [Rewrite.compact,Std.Legacy.Range.forIn_eq_forIn_range',List.forIn_pure_yield_eq_foldl] at member ⊢
  apply find_filter_names
  simp only [List.mem_append]
  exact Or.inl (Or.inl member)

private theorem scanLocals_cursor (fn : Function) (h : Spine fn.body) (a : LoopAnn)
    (ann : outerAnn fn.body = some a)
    (stable : ∀ env, DollarEnv env → mapAnn env a = expectedAnnotation) :
    (Rewrite.scanLocals fn).locals.find? (·.name == "i@1393") = fn.locals.find? (·.name == "i@1393") := by
  let taken := Validator.Lower.FragmentV1.addressTaken fn.body
  let constants := constantsFor fn
  let mapped := Rewrite.mapStmt id id (Rewrite.subst constants) fn.body
  let pruned := Rewrite.prune ((Rewrite.reads mapped ++ Rewrite.writes mapped).filter
    (fun n => !(constants.lookup n).isSome)) mapped
  let forwarded := (Rewrite.forwardIR taken pruned []).1
  let collapsed := Rewrite.collapse fn.locals forwarded
  let first := Rewrite.compact {fn with body := collapsed}
  have mappedSpine : Spine mapped := map_spine constants h
  have prunedSpine : Spine pruned := prune_spine _ mappedSpine
  have forwardedSpine : Spine forwarded := forward_spine _ _ prunedSpine
  have collapsedSpine : Spine collapsed := collapse_spine _ forwardedSpine
  have collapsedAnn : outerAnn collapsed = some expectedAnnotation := by
    rw [collapse_annotation _ forwardedSpine,forward_annotation _ _ prunedSpine,
      prune_annotation _ mappedSpine,map_annotation _ h,ann,Option.map_some,
      stable constants (constants_dollar fn)]
  have firstSpine : Spine first.body := compact_spine _ collapsedSpine
  have firstAnn : outerAnn first.body = some expectedAnnotation :=
    (compact_annotation _ collapsedSpine).trans collapsedAnn
  have lastAnn : outerAnn (Rewrite.forwardIR taken first.body []).1 = some expectedAnnotation :=
    (forward_annotation _ _ firstSpine).trans firstAnn
  change (Rewrite.compact {first with body := (Rewrite.forwardIR taken first.body []).1}).locals.find?
    (·.name == "i@1393") = _
  rw [compact_cursor _ (forward_spine _ _ firstSpine) lastAnn]
  exact compact_cursor _ collapsedSpine collapsedAnn

theorem cursor_decl : shapeScan.locals.find? (·.name == "i@1393") =
    some ⟨"i@1393", .int .w64 .unsigned .size, "i@1393"⟩ := by
  have sourceSpine : Spine LaserFragment.fn_934.body := by
    refine ⟨Scan.initialization,Scan.prep,Scan.condition,Scan.annotation,Scan.body,?_⟩
    have zero32 : u32 0 = .bits .w32 0 := by decide
    simpa only [Scan.outer,ret,zero32] using Scan.body_shape
  have sourceAnn : outerAnn LaserFragment.fn_934.body = some Scan.annotation := rfl
  have first := scanLocals_cursor _ sourceSpine _ sourceAnn map_frozen_annotation
  have firstAnn := scanLocals_annotation _ sourceSpine _ sourceAnn map_frozen_annotation
  have second := scanLocals_cursor _ (scanLocals_spine _ sourceSpine) _ firstAnn map_expected_annotation
  exact second.trans (first.trans (by rfl))

#print axioms scan_spine
#print axioms body_shape
#print axioms outer_shape
#print axioms annotation_eq
#print axioms cursor_decl
end S4Shape.V2.ScanProgress
