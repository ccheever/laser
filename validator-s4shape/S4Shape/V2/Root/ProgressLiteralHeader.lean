import S4Shape.V2.Root.ProgressLiteralEntryReplay

/-!
[inferred] Replay the outer loop's real annotation checks, empty preparation,
condition, rank and decrease check. The source header prepares two deleted
locals; the literal leaves all scalar cells unchanged.
-- @ref LLP 0002.003#118-s4-the-route — close loop administration by evaluating the literal annotation and condition.
-/
namespace S4Shape.V2.RootProgress.Literal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open Hoare.CoreRules
set_option maxRecDepth 32768
set_option maxHeartbeats 600000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

private def invSite : Site := ⟨"lexer.lsr",204,20,[]⟩
private def countSite : Site := ⟨"lexer.lsr",204,59,[]⟩
private def baseLe : Expr := .binary .le .unsigned (.local "s@5117.base") (.local "n@4773")
private def countGe : Expr := .binary .ge .unsigned (.local "count@5214") (.lit (u64 1))

theorem annotation_invariants : annotation.invariants = [
    ⟨.orElse (.boolNot baseLe) (.lit (.bool true)),invSite⟩,
    ⟨.andThen baseLe (.binary .le .unsigned (.local "n@4773") (.lit (u64 16777214))),invSite⟩,
    ⟨.orElse (.boolNot countGe) (.lit (.bool true)),countSite⟩,
    ⟨.andThen countGe (.binary .le .unsigned (.local "count@5214") (.lit (u64 5793))),countSite⟩] := rfl

theorem annotation_rank : annotation.rank = .binary .sub .unsigned (.local "n@4773") (.local "s@5117.base") := rfl

theorem annotation_rank_checks : annotation.rankChecks = [
    ⟨.safe .sub .unsigned (.local "n@4773") (.local "s@5117.base") 0 9007199254740991,
      ⟨"lexer.lsr",204,97,[]⟩⟩] := rfl

theorem header_checks (d : Config) (n base count : Nat) (maximum : n ≤ 16777214)
    (baseBound : base ≤ n) (countLower : 1 ≤ count) (countUpper : count ≤ 5793)
    (reads : Inputs d [("s@5117.base",u64 base),("n@4773",u64 n),("count@5214",u64 count)]) :
    checkClauses d.frame d.state annotation.invariants = .ok none := by
  have hb := reads ("s@5117.base",u64 base) (by simp)
  have hn := reads ("n@4773",u64 n) (by simp)
  have hc := reads ("count@5214",u64 count) (by simp)
  simp (disch := omega) [annotation_invariants,baseLe,countGe,checkClauses,evalBool,eval,hb,hn,hc,
    baseBound,maximum,countLower,countUpper,u64,unsigned_le,unsigned_ge,Value.asBool,Width.bits,
    Nat.mod_eq_of_lt,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem header_test (d : Config) (n base : Nat) (maximum : n ≤ 16777214) (baseBound : base ≤ n)
    (baseRead : d.frame.read d.state "s@5117.base" = .ok (u64 base))
    (lengthRead : d.frame.read d.state "n@4773" = .ok (u64 n)) :
    evalBool d.frame d.state condition = .ok (decide (base < n)) := by
  simp (disch := omega) [condition_shape,evalBool,eval,baseRead,lengthRead,u64,unsigned_lt,Width.bits,
    Nat.mod_eq_of_lt,Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem header_rank_checks (d : Config) (n base : Nat) (maximum : n ≤ 16777214) (baseBound : base ≤ n)
    (baseRead : d.frame.read d.state "s@5117.base" = .ok (u64 base))
    (lengthRead : d.frame.read d.state "n@4773" = .ok (u64 n)) :
    checkClauses d.frame d.state annotation.rankChecks = .ok none := by
  simp [annotation_rank_checks,checkClauses,evalBool,eval,baseRead,lengthRead,u64,
    safe_size_sub n base baseBound (by omega),Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem header_rank_value (d : Config) (n base : Nat) (maximum : n ≤ 16777214) (baseBound : base ≤ n)
    (baseRead : d.frame.read d.state "s@5117.base" = .ok (u64 base))
    (lengthRead : d.frame.read d.state "n@4773" = .ok (u64 n)) :
    eval d.frame d.state annotation.rank = .ok (u64 (n-base)) := by
  simp [annotation_rank,eval,baseRead,lengthRead,u64,unsigned_sub,
    ofNat64_sub n base (by omega) baseBound,Bind.bind,Except.bind]

theorem literal_header_admission (af av : EntryInput) (h : RootSplit.Head) (d : Config)
    (inv : RootSplit.HeaderInv af h) (paired : HeaderPair af h d) :
    Nonempty (ReplayPrefix av d {d with todo :=
      if h.s.base < af.n then (Task.stmt body :: marker h.s.base af.n) else outerRest}) := by
  have current := RootPhysical.header_current inv
  have maximum : af.n ≤ 16777214 := current.1.1.1.1
  have baseBound : h.s.base ≤ af.n := inv.1.2.1.2.2.2.2.1
  have stack : IndentStack af h.c af.scratch h.count h.s.base := inv.1.2.2.2.2.2.2.2.2.2.1
  have reads : Inputs d [("s@5117.base",u64 h.s.base),("n@4773",u64 af.n),("count@5214",u64 h.count)] := by
    intro nv member
    have source : h.c.frame.read h.c.state nv.1 = .ok nv.2 := by
      simp only [List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl | rfl
      · exact current.2.2.2.2.1 ("s@5117.base",u64 h.s.base) (by simp [LexState.values])
      · exact current.2.2.2.2.1 ("n@4773",u64 af.n) (by simp)
      · exact current.2.2.2.2.1 ("count@5214",u64 h.count) (by simp)
    have name : nv.1 ∈ headerNames := by
      simp only [List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl | rfl <;> simp [headerNames,RootSplit.Observation.keep]
    rw [← paired.1.reads nv.1 name]
    exact source
  have baseRead := reads ("s@5117.base",u64 h.s.base) (by simp)
  have lengthRead := reads ("n@4773",u64 af.n) (by simp)
  let testTask := Task.loopTest prep condition annotation body h.previous
  let d0 := {d with todo := .stmt prep :: testTask :: outerRest}
  let d1 := {d with todo := .stmt .skip :: .stmt .skip :: testTask :: outerRest}
  let d2 := {d with todo := .stmt .skip :: testTask :: outerRest}
  let d3 := {d with todo := testTask :: outerRest}
  let p0 : ReplayPrefix av d d0 := .single av _ _ (by
    have law := step_loopHead shapeProgram {d with todo := outerRest}
      (prep := prep) (cond := condition) (body := body) (previous := h.previous)
      (header_checks d af.n h.s.base h.count maximum baseBound stack.1 stack.2.1 reads)
    have restore : {d with todo := headTasks h.previous} = d := Split.restore_todo paired.2
    change step shapeProgram {d with todo := headTasks h.previous} = .next d0 at law
    rw [restore] at law
    exact law) (Or.inl rfl) (fun _ _ _ _ _ => rfl)
  let p1 : ReplayPrefix av d0 d1 := .single av _ _
    (by simp only [step,perform,d0,prep_shape,performStmt]; rfl) (Or.inl rfl) (fun _ _ _ _ _ => rfl)
  let p2 : ReplayPrefix av d1 d2 := .single av _ _ rfl (Or.inl rfl) (fun _ _ _ _ _ => rfl)
  let p3 : ReplayPrefix av d2 d3 := .single av _ _ rfl (Or.inl rfl) (fun _ _ _ _ _ => rfl)
  have test := header_test d af.n h.s.base maximum baseBound baseRead lengthRead
  by_cases inside : h.s.base < af.n
  · have tested : evalBool d.frame d.state condition = .ok true := by simpa [inside] using test
    have next := step_loopTest_true (prep := prep) (body := body) (previous := h.previous)
      shapeProgram {d with todo := outerRest} (af.n-h.s.base) tested (by rfl)
      (header_rank_checks d af.n h.s.base maximum baseBound baseRead lengthRead)
      (by rfl) (by rw [annotation_rank]; rfl)
      (header_rank_value d af.n h.s.base maximum baseBound baseRead lengthRead)
      (by omega) inv.2.2.2.2.2.2
    let final := {d with todo := .stmt body :: marker h.s.base af.n}
    let p4 : ReplayPrefix av d3 final := .single av _ _ next (Or.inl rfl) (fun _ _ _ _ _ => rfl)
    simpa only [inside,↓reduceIte] using
      (show Nonempty (ReplayPrefix av d final) from ⟨p0.trans (p1.trans (p2.trans (p3.trans p4)))⟩)
  · have tested : evalBool d.frame d.state condition = .ok false := by simpa [inside] using test
    have next := step_loopTest_false (prep := prep) (body := body) (ann := annotation) (previous := h.previous)
      shapeProgram {d with todo := outerRest} tested
    let final := {d with todo := outerRest}
    let p4 : ReplayPrefix av d3 final := .single av _ _ next (Or.inl rfl) (fun _ _ _ _ _ => rfl)
    simpa only [inside,↓reduceIte] using
      (show Nonempty (ReplayPrefix av d final) from ⟨p0.trans (p1.trans (p2.trans (p3.trans p4)))⟩)

#print axioms literal_header_admission
end S4Shape.V2.RootProgress.Literal
