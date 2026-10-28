import S6.Helpers.TrimmedSource

-- @ref LLP 0002.003.001#8-the-s6-pilot — one generic backward-step model covers every source branch and finite loop exit.
namespace S6.Pilot.TrimmedScope
open Validator Validator.Showcase.FragmentV1 Surface
open Validator.Showcase.FragmentV1.Lexer Simple Hoare
open ScopedReplay
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {ir : Config} {ctx : Surface.Context} {begin finish cursor : Nat}
variable {loans : List String} [ClearLoans loans]

def stepContext (ctx : Surface.Context) (a : EntryInput) (mem : Mem) (begin cursor : Nat) : Surface.Context :=
  let c := byteAt a mem (cursor-1)
  let ctx := ctx.set "c" (Val.nat .u8 c)
  if trimAscii c then ctx.set "end" (Val.nat .size (cursor-1))
  else if trimTwo a mem begin cursor c then ctx.set "end" (Val.nat .size (cursor-2))
  else if begin+3 ≤ cursor then
    let x := byteAt a mem (cursor-3)
    let y := byteAt a mem (cursor-2)
    let ctx := (ctx.set "a" (Val.nat .u8 x)).set "d" (Val.nat .u8 y)
    if trimThreeBytes x y c then ctx.set "end" (Val.nat .size (cursor-3)) else ctx
  else ctx

def sourceFlow (delta : Nat) : Surface.Flow := if delta = 0 then .breakLoop else .continueLoop

theorem step_path (h : Header a ir ctx begin finish cursor) (more : begin < cursor) :
    TemplateReplay (writes := ["end"]) (loans := loans) fullLayouts fullProgram body ctx
      (sourceFlow (trimDelta a ir.state.mem begin cursor)) (stepContext ctx a ir.state.mem begin cursor) := by
  have hn : a.n ≤ 16777214 := h.source.1.1.1
  obtain ⟨lo,hi,hf⟩ := h.bounds
  let c := byteAt a ir.state.mem (cursor-1)
  let cc := ctx.set "c" (Val.nat .u8 c)
  have hc : Header a ir cc begin finish cursor := h.set_aux "c" _ (by simp)
  have cr : cc.read "c" = .ok (Val.nat .u8 c) := read_set_scalar _ _ _ _
  have small : c < 256 := (ir.state.mem _).isLt
  change TemplateReplay (writes := ["end"]) (loans := loans) fullLayouts fullProgram (.binding false "c" none _ :: _) _ _ _
  apply TemplateReplay.binding (writes := ["end"]) (loans := loans) (sub_index (loans := loans) h 1 (by omega) (by decide))
  apply TemplateReplay.branch (writes := ["end"]) (loans := loans) (ascii_path (loans := loans) cr small)
  by_cases ascii : trimAscii c = true
  · have delta : trimDelta a ir.state.mem begin cursor = 1 := by simp only [trimDelta,← show c = byteAt a ir.state.mem (cursor-1) from rfl,ascii,ite_true]
    simp only [ascii,ite_true,List.cons_append,List.nil_append]
    rw [delta]
    simp only [stepContext,← show c = byteAt a ir.state.mem (cursor-1) from rfl,ascii,ite_true]
    change TemplateReplay (writes := ["end"]) (loans := loans) fullLayouts fullProgram
      (.subAssign (.local "end") (.num .size 1) :: .continueLoop :: _) cc .continueLoop
      (cc.set "end" (Val.nat .size (cursor-1)))
    exact TemplateReplay.sub_local (writes := ["end"]) (loans := loans) hc.bindings.cursor
      (by change cursor < 2^64; omega) (by decide) (by decide) (by omega)
      (TemplateReplay.continueLoop (writes := ["end"]) (loans := loans))
  · simp only [ascii,Bool.false_eq_true,ite_false,List.nil_append]
    apply TemplateReplay.branch (writes := ["end"]) (loans := loans) (two_path (loans := loans) hc cr small)
    by_cases two : trimTwo a ir.state.mem begin cursor c = true
    · have gap : begin+2 ≤ cursor := by
        have all := two
        simp only [trimTwo,Bool.and_eq_true,decide_eq_true_eq] at all
        exact all.1.1
      have delta : trimDelta a ir.state.mem begin cursor = 2 := by simp only [trimDelta,← show c = byteAt a ir.state.mem (cursor-1) from rfl,ascii,two,Bool.false_eq_true,ite_false,ite_true]
      simp only [two,ite_true,List.cons_append,List.nil_append]
      rw [delta]
      simp only [stepContext,← show c = byteAt a ir.state.mem (cursor-1) from rfl,ascii,two,Bool.false_eq_true,ite_false,ite_true]
      change TemplateReplay (writes := ["end"]) (loans := loans) fullLayouts fullProgram
        (.subAssign (.local "end") (.num .size 2) :: .continueLoop :: _) cc .continueLoop
        (cc.set "end" (Val.nat .size (cursor-2)))
      exact TemplateReplay.sub_local (writes := ["end"]) (loans := loans) hc.bindings.cursor
        (by change cursor < 2^64; omega) (by decide) (by decide) (by omega)
        (TemplateReplay.continueLoop (writes := ["end"]) (loans := loans))
    · simp only [two,Bool.false_eq_true,ite_false,List.nil_append]
      apply TemplateReplay.branch (writes := ["end"]) (loans := loans) (gap_path (loans := loans) hc 3 (by decide))
      by_cases gap : begin+3 ≤ cursor
      · simp only [gap,decide_true,ite_true,List.cons_append,List.nil_append]
        apply TemplateReplay.binding (writes := ["end"]) (loans := loans) (sub_index (loans := loans) hc 3 (by omega) (by decide))
        let ca := cc.set "a" (Val.nat .u8 (byteAt a ir.state.mem (cursor-3)))
        have ha : Header a ir ca begin finish cursor := hc.set_aux "a" _ (by simp)
        apply TemplateReplay.binding (writes := ["end"]) (loans := loans) (sub_index (loans := loans) ha 2 (by omega) (by decide))
        let cd := ca.set "d" (Val.nat .u8 (byteAt a ir.state.mem (cursor-2)))
        have hd : Header a ir cd begin finish cursor := ha.set_aux "d" _ (by simp)
        have ar : cd.read "a" = .ok (Val.nat .u8 (byteAt a ir.state.mem (cursor-3))) :=
          (read_set_other _ _ _ _ (by decide)).trans (read_set_scalar _ _ _ _)
        have dr : cd.read "d" = .ok (Val.nat .u8 (byteAt a ir.state.mem (cursor-2))) := read_set_scalar _ _ _ _
        have cr' : cd.read "c" = .ok (Val.nat .u8 c) :=
          (read_set_other _ _ _ _ (by decide)).trans ((read_set_other _ _ _ _ (by decide)).trans cr)
        apply TemplateReplay.branch (writes := ["end"]) (loans := loans)
          (three_path (loans := loans) ar dr cr' (ir.state.mem _).isLt (ir.state.mem _).isLt small)
        by_cases three : trimThreeBytes (byteAt a ir.state.mem (cursor-3)) (byteAt a ir.state.mem (cursor-2)) c = true
        · have delta : trimDelta a ir.state.mem begin cursor = 3 := by simp only [trimDelta,← show c = byteAt a ir.state.mem (cursor-1) from rfl,ascii,two,trimThree,gap,decide_true,Bool.true_and,three,Bool.false_eq_true,ite_false,ite_true]
          simp only [three,ite_true,List.cons_append,List.nil_append]
          rw [delta]
          simp only [stepContext,← show c = byteAt a ir.state.mem (cursor-1) from rfl,ascii,two,gap,three,Bool.false_eq_true,ite_false,ite_true]
          change TemplateReplay (writes := ["end"]) (loans := loans) fullLayouts fullProgram
            (.subAssign (.local "end") (.num .size 3) :: .continueLoop :: _) cd .continueLoop
            (cd.set "end" (Val.nat .size (cursor-3)))
          exact TemplateReplay.sub_local (writes := ["end"]) (loans := loans) hd.bindings.cursor
            (by change cursor < 2^64; omega) (by decide) (by decide) (by omega)
            (TemplateReplay.continueLoop (writes := ["end"]) (loans := loans))
        · have delta : trimDelta a ir.state.mem begin cursor = 0 := by simp only [trimDelta,← show c = byteAt a ir.state.mem (cursor-1) from rfl,ascii,two,trimThree,gap,decide_true,Bool.true_and,three,Bool.false_eq_true,ite_false]
          simp only [three,Bool.false_eq_true,ite_false,List.nil_append]
          rw [delta]
          simp only [stepContext,← show c = byteAt a ir.state.mem (cursor-1) from rfl,ascii,two,gap,three,Bool.false_eq_true,ite_false,ite_true]
          change TemplateReplay (writes := ["end"]) (loans := loans) fullLayouts fullProgram [.breakLoop] cd .breakLoop cd
          exact TemplateReplay.breakLoop
      · have delta : trimDelta a ir.state.mem begin cursor = 0 := by simp only [trimDelta,← show c = byteAt a ir.state.mem (cursor-1) from rfl,ascii,two,trimThree,gap,decide_false,Bool.false_and,Bool.false_eq_true,ite_false]
        simp only [gap,decide_false,Bool.false_eq_true,ite_false,List.nil_append]
        rw [delta]
        simp only [stepContext,← show c = byteAt a ir.state.mem (cursor-1) from rfl,ascii,two,gap,Bool.false_eq_true,ite_false]
        change TemplateReplay (writes := ["end"]) (loans := loans) fullLayouts fullProgram [.breakLoop] cc .breakLoop cc
        exact TemplateReplay.breakLoop

theorem step_header (h : Header a ir ctx begin finish cursor) (more : begin < cursor) :
    Header a ir (stepContext ctx a ir.state.mem begin cursor) begin finish (cursor-trimDelta a ir.state.mem begin cursor) := by
  let c := byteAt a ir.state.mem (cursor-1)
  have hc := h.set_aux "c" (Val.nat .u8 c) (by simp)
  have bounds := trim_delta_bounds (a := a) (mem := ir.state.mem) more
  have hi := h.bounds.2.1
  by_cases ascii : trimAscii c = true
  · have delta : trimDelta a ir.state.mem begin cursor = 1 := by simp only [trimDelta,← show c = byteAt a ir.state.mem (cursor-1) from rfl,ascii,ite_true]
    rw [delta] at bounds ⊢
    simpa only [stepContext,← show c = byteAt a ir.state.mem (cursor-1) from rfl,ascii,ite_true] using
      hc.set_end (cursor-1) bounds.1 (by omega)
  · by_cases two : trimTwo a ir.state.mem begin cursor c = true
    · have delta : trimDelta a ir.state.mem begin cursor = 2 := by simp only [trimDelta,← show c = byteAt a ir.state.mem (cursor-1) from rfl,ascii,two,Bool.false_eq_true,ite_false,ite_true]
      rw [delta] at bounds ⊢
      simpa only [stepContext,← show c = byteAt a ir.state.mem (cursor-1) from rfl,ascii,two,Bool.false_eq_true,ite_false,ite_true] using
        hc.set_end (cursor-2) bounds.1 (by omega)
    · by_cases gap : begin+3 ≤ cursor
      · have hd := (hc.set_aux "a" (Val.nat .u8 (byteAt a ir.state.mem (cursor-3))) (by simp)).set_aux "d" (Val.nat .u8 (byteAt a ir.state.mem (cursor-2))) (by simp)
        by_cases three : trimThreeBytes (byteAt a ir.state.mem (cursor-3)) (byteAt a ir.state.mem (cursor-2)) c = true
        · have delta : trimDelta a ir.state.mem begin cursor = 3 := by simp only [trimDelta,← show c = byteAt a ir.state.mem (cursor-1) from rfl,ascii,two,trimThree,gap,decide_true,Bool.true_and,three,Bool.false_eq_true,ite_false,ite_true]
          rw [delta] at bounds ⊢
          simpa only [stepContext,← show c = byteAt a ir.state.mem (cursor-1) from rfl,ascii,two,gap,three,Bool.false_eq_true,ite_false,ite_true] using
            hd.set_end (cursor-3) bounds.1 (by omega)
        · have delta : trimDelta a ir.state.mem begin cursor = 0 := by simp only [trimDelta,← show c = byteAt a ir.state.mem (cursor-1) from rfl,ascii,two,trimThree,gap,decide_true,Bool.true_and,three,Bool.false_eq_true,ite_false]
          simpa only [stepContext,← show c = byteAt a ir.state.mem (cursor-1) from rfl,ascii,two,gap,three,delta,Bool.false_eq_true,ite_false,ite_true,Nat.sub_zero] using hd
      · have delta : trimDelta a ir.state.mem begin cursor = 0 := by simp only [trimDelta,← show c = byteAt a ir.state.mem (cursor-1) from rfl,ascii,two,trimThree,gap,decide_false,Bool.false_and,Bool.false_eq_true,ite_false]
        simpa only [stepContext,← show c = byteAt a ir.state.mem (cursor-1) from rfl,ascii,two,gap,delta,Bool.false_eq_true,ite_false,Nat.sub_zero] using hc

theorem step_heap : (stepContext ctx a mem begin cursor).heap = ctx.heap := by
  simp only [stepContext]
  (repeat' split) <;> rfl

#print axioms step_path
#print axioms step_header
#print axioms step_heap
end S6.Pilot.TrimmedScope
