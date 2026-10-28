import S6.ScanLine.Body

/-!
[inferred] One induction on end-i composes every outer-body arm. It checks the
actual IR and source invariant/rank timing and retains arbitrary callers.
-- @ref LLP 0002.003.001#8-the-s6-pilot — complete outer-loop joint.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 18000000

inductive OuterResult (a : EntryInput) (c : Config) (s : Scope) (previous : Option (List Nat)) (rest : List Task) : Prop where
  | normal (t : Config) (final : Scope)
      (path : SafePath a c t) (frame : t.frame=c.frame) (callers : t.callers=c.callers) (todo : t.todo=rest)
      (body : LoopPrefix fullLayouts fullProgram condition invariants rank loopBody (sourcePrevious previous) s .normal final)
      (shared : SharedStateAgree scanLineFn c.frame t.state final.context) : OuterResult a c s previous rest
  | returned (t : Config) (final : Scope) (code : Nat)
      (path : SafePath a c t) (frame : t.frame=c.frame) (callers : t.callers=c.callers)
      (pending : PendingReturn [u32 code] t)
      (body : LoopPrefix fullLayouts fullProgram condition invariants rank loopBody (sourcePrevious previous) s (.returned (Val.nat .u32 code)) final)
      (shared : SharedStateAgree scanLineFn c.frame t.state final.context) : OuterResult a c s previous rest

theorem outer_loop_joint (callees : Callees) :
    ∀ (a : EntryInput) (initial current : LexState) (start finish cursor available bad : Nat) (c : Config) (s : Scope)
      (previous : Option (List Nat)) (rest : List Task),
      LoopHeader a initial start finish available c s current cursor bad →
      c.todo=ScanSplit.headTasks previous rest →
      (previous=none ∨ ∃ old, previous=some [old] ∧ finish-cursor < old) →
      OuterResult a c s previous rest := by
  intro a initial
  suffices ∀ n (current : LexState) start finish cursor available bad (c : Config) (s : Scope) previous rest,
      finish-cursor=n → LoopHeader a initial start finish available c s current cursor bad →
      c.todo=ScanSplit.headTasks previous rest →
      (previous=none ∨ ∃ old, previous=some [old] ∧ finish-cursor < old) → OuterResult a c s previous rest by
    intro current start finish cursor available bad c s previous rest header todo decrease
    exact this _ current start finish cursor available bad c s previous rest rfl header todo decrease
  intro n
  induction n using Nat.strongRecOn with
  | ind n ih =>
    intro current start finish cursor available bad c s previous rest equal header todo decrease
    have ordered : cursor ≤ finish := header.inv.2.2.2.2.2.1
    have bound : finish ≤ a.n := header.inv.2.2.2.2.2.2.1
    have hn := header.source.view.maxInput
    let base := {c with todo := rest}
    obtain ⟨q,admission,invQ,endQ,todoQ⟩ := Scan.loop_admission a base initial current start finish cursor available previous
      header.live.shape header.live.distinct header.inv header.endInput decrease
    have admission : CoreRules.ReadPath lexerS3 a Scan.scanReadonly c q := by
      change CoreRules.ReadPath lexerS3 a Scan.scanReadonly {c with todo := ScanSplit.headTasks previous rest} q at admission
      rwa [Split.restore_todo todo] at admission
    have admissionCopy := admission
    obtain ⟨_,_,_,_,frameQ,callersQ,_⟩ := admissionCopy
    have safe := SafePath.of_alloc (read_path_alloc admission (fun _ member => member))
    have headerQ := header.after_admission admission invQ endQ
    have test := outer_test header.source ordered bound
    by_cases inside : cursor < finish
    · have qTodo : q.todo=.stmt Scan.body::ScanSplit.marker finish cursor rest := by simpa only [inside,ite_true,base,ScanSplit.marker] using todoQ
      let bodyBase := {q with todo := ScanSplit.marker finish cursor rest}
      have bodyHeader : LoopHeader a initial start finish available bodyBase s current cursor bad := headerQ.with_todo _
      have sourceTrue : ExprPath fullLayouts fullProgram condition s (.bool true) s := by simpa only [inside,decide_true] using test
      have measure := outer_rank header.source ordered bound
      have integer := size_asInt (finish-cursor) (by omega : finish-cursor < 2^64)
      have valid := source_previous_valid decrease
      cases body_joint callees bodyHeader rfl inside with
      | advance t final afterState next nextBad mode bodyPath frame callers tTodo sourceBody back nextHeader smaller =>
        have bodyPath : SafePath a q t := by
          change SafePath a {q with todo := .stmt Scan.body::ScanSplit.marker finish cursor rest} t at bodyPath
          rwa [Split.restore_todo qTodo] at bodyPath
        have joined := safe.trans bodyPath
        have nextInv := outer_invariants nextHeader.source nextHeader.inv.2.2.2.2.2.1 nextHeader.inv.2.2.2.2.2.2.1
        have tail := ih (finish-next) (by omega) afterState start finish next available nextBad t final (some [finish-cursor]) rest
          rfl nextHeader tTodo (Or.inr ⟨finish-cursor,rfl,smaller⟩)
        cases tail with
        | normal u done tailPath uFrame uCallers uTodo tailBody shared =>
          exact .normal u done (joined.trans tailPath) (uFrame.trans (frame.trans frameQ)) (uCallers.trans (callers.trans callersQ)) uTodo
            (LoopPrefix.next sourceTrue measure integer valid sourceBody.to_path back nextInv tailBody)
            (by simpa only [frame,bodyBase,frameQ] using shared)
        | returned u done code tailPath uFrame uCallers pending tailBody shared =>
          exact .returned u done code (joined.trans tailPath) (uFrame.trans (frame.trans frameQ)) (uCallers.trans (callers.trans callersQ)) pending
            (LoopPrefix.next sourceTrue measure integer valid sourceBody.to_path back nextInv tailBody)
            (by simpa only [frame,bodyBase,frameQ] using shared)
      | break_ t final bodyPath frame callers tTodo sourceBody nextHeader =>
        have bodyPath : SafePath a q t := by
          change SafePath a {q with todo := .stmt Scan.body::ScanSplit.marker finish cursor rest} t at bodyPath
          rwa [Split.restore_todo qTodo] at bodyPath
        exact .normal t final (safe.trans bodyPath) (frame.trans frameQ) (callers.trans callersQ) tTodo
          (LoopPrefix.break_ sourceTrue measure integer valid sourceBody.to_path (outer_invariants nextHeader.source ordered bound))
          (by simpa only [frame,bodyBase,frameQ] using nextHeader.shared)
      | returned t final code bodyPath frame callers pending sourceBody shared =>
        have bodyPath : SafePath a q t := by
          change SafePath a {q with todo := .stmt Scan.body::ScanSplit.marker finish cursor rest} t at bodyPath
          rwa [Split.restore_todo qTodo] at bodyPath
        exact .returned t final code (safe.trans bodyPath) (frame.trans frameQ) (callers.trans callersQ) pending
          (LoopPrefix.return_ sourceTrue measure integer valid sourceBody.to_path)
          (by simpa only [bodyBase,frameQ] using shared)
    · have sourceFalse : ExprPath fullLayouts fullProgram condition s (.bool false) s := by simpa only [inside,decide_false] using test
      have qTodo : q.todo=rest := by simpa only [inside,ite_false,base] using todoQ
      exact .normal q s safe frameQ callersQ qTodo (LoopPrefix.stop sourceFalse) (by simpa only [frameQ] using headerQ.shared)

#print axioms outer_loop_joint
end S6.ScanLine
