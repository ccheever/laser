import S6.ScanLine.Fraction
import S6.ScanLine.ExponentSource
import Validator.Showcase.LexerCore.ScanDecimal.Exponent

/-!
[inferred] Decimal prefix composition reaches the overflow boundary with the
same endpoint and exponent flag, preserving every shared observation.
-- @ref LLP 0002.003.001#8-the-s6-pilot — compose the numeric loops and finite source branches.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
variable {a : EntryInput} {s : Scope} {pos finish : Nat}

def numberMarker (a : EntryInput) (memory : Mem) (pos finish : Nat) : Nat :=
  ScanDecimal.fractionEnd a memory (ScanDecimal.endpoint a memory pos finish) finish
def numberEnd (a : EntryInput) (memory : Mem) (pos finish : Nat) : Nat :=
  ScanDecimal.numberEnd a memory (numberMarker a memory pos finish) finish
def numberFlag (a : EntryInput) (memory : Mem) (pos finish : Nat) : Bool :=
  ScanDecimal.exponentOK a memory (numberMarker a memory pos finish) finish
def numberPrefix : List Surface.Stmt := decimal.take 4
def numberPrefixIR : Validator.Showcase.FragmentV1.Stmt := .seq ScanDecimal.mantissa ScanDecimal.exponent

theorem number_prefix_shape : numberPrefix = [digitLoop,fractionStmt,.letMut "exponent" (.boolean false),exponentStmt] := rfl

theorem number_prefix_source (header : CursorScope a s pos finish) (ordered : pos ≤ finish) (bound : finish ≤ a.n) :
    ∃ final, Prefix fullLayouts fullProgram numberPrefix s .normal final ∧
      CursorScope a final (numberEnd a s.context.heap.mem pos finish) finish ∧
      LocalEffect numberPrivate s final ∧
      machineRead final.context final.loans "exponent" = .ok (.bool (numberFlag a s.context.heap.mem pos finish)) := by
  obtain ⟨whole,wholePath,wholeHeader,wholeEffect,lower,upper⟩ := digit_loop_source header ordered bound
  obtain ⟨fraction,fractionPath,fractionHeader,fractionEffect⟩ := fraction_source wholeHeader upper bound
  have markerBounds := ScanDecimal.fraction_bounds a s.context.heap.mem
    (ScanDecimal.endpoint a s.context.heap.mem pos finish) finish upper
  have fractionHeap : fraction.context.heap = s.context.heap := fractionEffect.heap.trans wholeEffect.heap
  have markerHeader : CursorScope a fraction (numberMarker a s.context.heap.mem pos finish) finish := by
    simpa only [numberMarker,wholeEffect.heap] using fractionHeader
  let initial := bind fraction "exponent" true (.bool false)
  have exponentHeader : CursorScope a initial (numberMarker a s.context.heap.mem pos finish) finish :=
    markerHeader.bind_aux (by decide) (by decide) (by decide) (by decide) (by decide) (by decide)
  have available : fraction.loans.contains "exponent" = false := markerHeader.locals "exponent" (by decide)
  have flagRead : machineRead initial.context initial.loans "exponent" = .ok (.bool false) := read_bind_bool available
  have flagWrite : (initial.readonly.contains "exponent" || initial.loans.contains "exponent") = false :=
    writable_bind_mutable available
  obtain ⟨final,exponentPath,finalHeader,exponentEffect,finalFlag⟩ :=
    exponent_source exponentHeader flagRead flagWrite markerBounds.2 bound
  have initPath : Prefix fullLayouts fullProgram [.letMut "exponent" (.boolean false),exponentStmt] fraction .normal final :=
    Prefix.letMut ExprPath.boolean exponentPath
  have wholePrivate : LocalEffect numberPrivate s whole := wholeEffect.widen (fun _ hm => List.mem_append_left _ hm)
  have fractionPrivate : LocalEffect numberPrivate whole fraction := fractionEffect.widen (fun _ hm => List.mem_append_left _ hm)
  have initEffect : LocalEffect numberPrivate fraction initial := LocalEffect.bind (by simp [numberPrivate])
  refine ⟨final,?_,?_,((wholePrivate.trans fractionPrivate).trans initEffect).trans exponentEffect,?_⟩
  · simpa only [number_prefix_shape,List.append_eq,List.cons_append,List.nil_append] using
      wholePath.append (fractionPath.append initPath)
  · simpa only [numberEnd,initial,bind_heap,fractionHeap] using finalHeader
  · simpa only [numberFlag,initial,bind_heap,fractionHeap] using finalFlag

theorem number_prefix_joint (_callees : Callees) (c : Config)
    (src : Source a c) (live : LiveFrame scanLineFn c)
    (inputs : Inputs c (ScanDecimal.numberEnv pos pos finish))
    (header : CursorScope a s pos finish)
    (shared : SharedStateAgree scanLineFn c.frame c.state s.context)
    (ordered : pos ≤ finish) (bound : finish ≤ a.n) :
    ∃ (t : Config) (final : Scope),
      Checked lexerS3 a numberPrefixIR c .normal [] t ∧
      t.frame = c.frame ∧ t.callers = c.callers ∧ ReadEffect ScanDecimal.numberKeep c.frame c.state t.state ∧
      Prefix fullLayouts fullProgram numberPrefix s .normal final ∧
      CursorScope a final (numberEnd a c.state.mem pos finish) finish ∧ LocalEffect numberPrivate s final ∧
      SharedStateAgree scanLineFn c.frame t.state final.context ∧
      Inputs t [("i@1393",u64 (numberEnd a c.state.mem pos finish)),("begin@1610",u64 pos),("end@1289",u64 finish),
        ("exponent@2293",.bool (numberFlag a c.state.mem pos finish))] ∧
      machineRead final.context final.loans "exponent" = .ok (.bool (numberFlag a c.state.mem pos finish)) := by
  let first := {c with todo := .stmt ScanDecimal.exponent :: c.todo}
  obtain ⟨me,mrun,mi,mend,mbegin,mflag⟩ := ScanDecimal.mantissa_certificate a c.state.mem pos finish src.1.1.1 ordered bound
  obtain ⟨m,mchecked,mframe,meffect,magree,_⟩ := ScanDecimal.number_exec_sound a first ScanDecimal.mantissa _ me
    live.shape live.distinct src (agrees_of_inputs inputs) mrun
  have mmem : m.state.mem = c.state.mem := meffect.1.2.1
  have markerBounds := ScanDecimal.fraction_bounds a c.state.mem (ScanDecimal.endpoint a c.state.mem pos finish) finish
    (ScanDecimal.endpoint_spec a c.state.mem pos finish ordered).2.1
  have mInputs : Inputs m (("exponent@2293",.bool false)::ScanDecimal.numberEnv pos (numberMarker a c.state.mem pos finish) finish) := by
    intro nv member
    simp only [ScanDecimal.numberEnv,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl
    · exact magree _ _ mflag
    · exact magree _ _ mi
    · exact magree _ _ mbegin
    · exact magree _ _ mend
  let second := {m with todo := c.todo}
  have msrc := Scan.source_of_read src mframe meffect
  obtain ⟨ee,erun,ei,eend,ebegin,eflag⟩ := ScanDecimal.exponent_certificate a m.state.mem pos
    (numberMarker a c.state.mem pos finish) finish src.1.1.1 markerBounds.2 bound
  obtain ⟨t,echecked,eframe,eeffect,eagree,_⟩ := ScanDecimal.number_exec_sound a second ScanDecimal.exponent _ ee
    (by simpa only [second,mframe,first] using live.shape)
    (by simpa only [second,mframe,first,CellDistinct,CoreRules.CellDistinct] using live.distinct) msrc (agrees_of_inputs mInputs) erun
  have whole : Checked lexerS3 a numberPrefixIR c .normal [] t := CoreRules.checked_seq mchecked echecked
  have effect : ReadEffect ScanDecimal.numberKeep c.frame c.state t.state :=
    meffect.trans (by simpa only [second,mframe,first] using eeffect)
  obtain ⟨final,path,after_,sourceEffect,flagRead⟩ := number_prefix_source header ordered bound
  have endEq : numberEnd a s.context.heap.mem pos finish = numberEnd a c.state.mem pos finish := by rw [shared.1]
  have flagEq : numberFlag a s.context.heap.mem pos finish = numberFlag a c.state.mem pos finish := by rw [shared.1]
  refine ⟨t,final,whole,eframe.trans mframe,?_,effect,path,by simpa only [endEq] using after_,sourceEffect,?_,?_,
    by simpa only [flagEq] using flagRead⟩
  · cases whole.segment <;> assumption
  · exact shared_read_effect (sourceEffect.shared_scan (by simp [numberPrivate]) (by simp [numberPrivate]) shared)
      (restrict_read effect (fun _ hm => List.mem_append_left _ hm))
  · intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl
    · simpa only [mmem,numberEnd,numberMarker] using eagree _ _ ei
    · exact eagree _ _ ebegin
    · exact eagree _ _ eend
    · simpa only [mmem,numberFlag,numberMarker] using eagree _ _ eflag

#print axioms number_prefix_joint
end S6.ScanLine
