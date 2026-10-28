import S6.ScanLine.ArmResult
import S6.ScanLine.IntegerResult
import S6.ScanLine.IdentifierArm
import S6.ScanLine.NumberArm
import S6.ScanLine.QuoteArmJoint

/-!
[inferred] Selected read-only arms share the same resource/candidate join.
Their source-local effects restore begin, bad_col and the token permissions.
-- @ref LLP 0002.003.001#8-the-s6-pilot — selected identifier, decimal and quote endpoints.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 10000000
variable {a : EntryInput} {origin c t : Config} {s final : Scope} {initial current : LexState}
  {start finish cursor available vendor next kind : Nat} {byte : BitVec 8}

theorem readonly_candidate (ready : RouteReady a origin c s initial current start finish cursor available vendor byte)
    (frame : t.frame=c.frame) (live : LiveFrame scanLineFn t)
    (memory : t.state.mem=c.state.mem) (initialized : t.state.initialized=c.state.initialized)
    (shared : SharedStateAgree scanLineFn c.frame t.state final.context)
    (fields : FieldsAgree final.context current) (locals : ArmLocals s final)
    (progress : cursor < next) (upper : next ≤ finish) (kindBound : kind ≤ 41)
    (cursorRead : t.frame.read t.state "i@1393" = .ok (u64 next))
    (beginRead : t.frame.read t.state "begin@1610" = .ok (u64 cursor))
    (kindRead : t.frame.read t.state "kind@1773" = .ok (u32 kind))
    (endRead : t.frame.read t.state "end@1289" = .ok (u64 finish)) :
    ScanSplit.Candidate a origin t initial current start finish cursor next available kind current.depth := by
  apply route_candidate ready live (source_of_same_bytes ready.inv.1 frame memory initialized)
    (tokens_of_same_bytes ready.inv.2.1 frame memory initialized)
    (pool_of_same_bytes ready.inv.2.2.1 frame memory initialized)
    (tokenPrefix_of_same_bytes (invariant_prefix ready.inv) memory initialized) progress upper kindBound (by omega)
    (by simpa only [frame] using shared) fields (locals.badRead.trans ready.badRead) cursorRead beginRead kindRead endRead

theorem identifier_selected (callees : Callees) (ready : RouteReady a origin c s initial current start finish cursor available vendor byte)
    (selected : vendor > cursor ∨ wordByte byte.toNat=true) :
    ArmResult a origin c s initial current start finish cursor available ScanSplit.IdentPunct.identifierBody identifier := by
  have bound : finish ≤ a.n := ready.inv.2.2.2.2.2.2.1
  have inputs : Inputs c [("vendor@1684",u64 vendor),("i@1393",u64 cursor),("end@1289",u64 finish)] := by
    intro pair member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl <;> exact ready.input _ (by simp [routeInput])
  obtain ⟨next,t,checked,frame,callers,effect,body,shared,header,live,src,reads,progress,upper⟩ :=
    identifier_arm_joint callees a c s cursor finish vendor ready.live ready.inv.1 inputs ready.header ready.vendorRead ready.shared
      ready.inside bound ready.vendorBound (by simpa only [ready.byteValue] using selected)
  have localEffect : LocalEffect ["i","kind"] s (identifierFinal s next) := identifier_source_effect
  have fields := fields_local ready.fields localEffect (by simp)
  have locals := ArmLocals.of_effect localEffect (by simp) (by simp) (by simp)
  have beginRead : t.frame.read t.state "begin@1610" = .ok (u64 cursor) := by
    rw [frame]
    exact (effect.params "begin@1610" (by simp [identifierKeep,ScanSplit.IdentPunct.extra])).trans
      (ready.input ("begin@1610",u64 cursor) (by simp [routeInput]))
  have endRead : t.frame.read t.state "end@1289" = .ok (u64 finish) := by
    rw [frame]
    exact (effect.params "end@1289" (by simp [identifierKeep,Scan.scanReadonly])).trans
      (ready.input ("end@1289",u64 finish) (by simp [routeInput]))
  have candidate := readonly_candidate ready frame live effect.memory effect.initialized shared fields locals progress upper (by decide : 1 ≤ 41)
    (reads ("i@1393",u64 next) (by simp)) beginRead (reads ("kind@1773",u32 1) (by simp)) endRead
  exact .normal t (identifierFinal s next) next 1 current.depth checked frame callers body shared candidate header fields locals
    (read_put_scalar (Bool.or_eq_false_iff.mp ready.header.caller.kind).2)

theorem number_selected (callees : Callees) (ready : RouteReady a origin c s initial current start finish cursor available vendor byte)
    (digit : digitByte byte.toNat=true) :
    ArmResult a origin c s initial current start finish cursor available ScanDecimal.arm decimal := by
  have input : Inputs c (ScanDecimal.numberEnv cursor cursor finish) := by
    intro pair member
    simp only [ScanDecimal.numberEnv,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl <;> exact ready.input _ (by simp [routeInput])
  obtain ⟨refuse,t,final,next,checked,frame,callers,effect,body,shared,header,progress,upper,reads,live,src,pool,kindRead,localEffect⟩ :=
    number_arm_joint callees a c s cursor finish ready.inv.1 ready.inv.2.2.1 ready.live input ready.header ready.beginRead ready.shared
      ready.inside ready.inv.2.2.2.2.2.2.1 (by simpa only [ready.byteValue] using digit)
  cases refuse
  · obtain ⟨kindIR,kindSource⟩ := kindRead rfl
    have fields := fields_local ready.fields localEffect (by simp [numberWrites,numberPrivate])
    have locals := ArmLocals.of_effect localEffect (by simp [numberWrites,numberPrivate]) (by simp [numberWrites,numberPrivate]) (by simp [numberWrites,numberPrivate])
    have candidate := readonly_candidate ready frame live effect.memory effect.initialized shared fields locals progress upper (by decide : 2 ≤ 41)
      (reads ("i@1393",u64 next) (by simp [ScanDecimal.numberEnv]))
      (reads ("begin@1610",u64 cursor) (by simp [ScanDecimal.numberEnv])) kindIR
      (reads ("end@1289",u64 finish) (by simp [ScanDecimal.numberEnv]))
    exact .normal t final next 2 current.depth checked frame callers body shared candidate header fields locals kindSource
  · exact .refused t final 3 checked frame callers body shared

theorem quote_selected (callees : Callees) (ready : RouteReady a origin c s initial current start finish cursor available vendor byte) :
    ArmResult a origin c s initial current start finish cursor available ScanSplit.Quoted.quoteArm quoted := by
  have input : Inputs c [("i@1393",u64 cursor),("end@1289",u64 finish)] := by
    intro pair member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl <;> exact ready.input _ (by simp [routeInput])
  obtain ⟨t,final,mode,sourceMode,next,checked,frame,callers,effect,live,src,body,flows,shared,header,progress,upper,cursorRead,kindRead,outcome,localEffect⟩ :=
    quote_arm_joint callees a c s cursor finish ready.inv.1 ready.live input ready.header ready.shared ready.inside ready.inv.2.2.2.2.2.2.1
  rcases outcome with normal | return4 | return5
  · subst mode
    cases flows
    obtain ⟨kindIR,kindSource⟩ := kindRead rfl
    have fields := fields_local ready.fields localEffect (by simp [quotePrivate])
    have locals := ArmLocals.of_effect localEffect (by simp [quotePrivate]) (by simp [quotePrivate]) (by simp [quotePrivate])
    have beginRead : t.frame.read t.state "begin@1610" = .ok (u64 cursor) := by
      rw [frame]
      exact (show c.frame.read t.state "begin@1610" = c.frame.read c.state "begin@1610" from
        effect.1.2.2.2.2.2 "begin@1610" (by simp [ScanSplit.Quoted.quoteKeep])).trans (ready.input ("begin@1610",u64 cursor) (by simp [routeInput]))
    have endRead : t.frame.read t.state "end@1289" = .ok (u64 finish) := by
      rw [frame]
      exact (show c.frame.read t.state "end@1289" = c.frame.read c.state "end@1289" from
        effect.1.2.2.2.2.2 "end@1289" (by simp [ScanSplit.Quoted.quoteKeep,Scan.scanReadonly])).trans (ready.input ("end@1289",u64 finish) (by simp [routeInput]))
    have candidate := readonly_candidate ready frame live effect.1.2.1 effect.1.2.2.1 shared fields locals progress upper (by decide : 3 ≤ 41)
      cursorRead beginRead kindIR endRead
    exact .normal t final next 3 current.depth checked frame callers body shared candidate header fields locals kindSource
  · subst mode
    cases flows with
    | returned values =>
      have resultEq := u32_result_value quoted_return_shape body.to_path values
      cases resultEq
      exact .refused t final 4 checked frame callers body shared
  · subst mode
    cases flows with
    | returned values =>
      have resultEq := u32_result_value quoted_return_shape body.to_path values
      cases resultEq
      exact .refused t final 5 checked frame callers body shared

#print axioms identifier_selected
#print axioms number_selected
#print axioms quote_selected
end S6.ScanLine
