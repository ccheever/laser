import S6.ScanLine.FrontJoint
import S6.ScanLine.Dispatch

/-!
[inferred] Vendor binding installs mutable kind before constructing the common
dispatch invariant. All inherited reservations and unrelated readonly names
are preserved, including on the first iteration.
-- @ref LLP 0002.003.001#8-the-s6-pilot — vendor prelude to the dispatcher.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
open ScanSplit.IdentPunct
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

theorem vendor_context (callees : Callees) (a : EntryInput) (origin c : Config) (s : Scope)
    (initial current : LexState) (start finish cursor available : Nat) (byte : BitVec 8)
    (live : LiveFrame scanLineFn c) (inv : ScanInvariant a c initial current start finish cursor available)
    (originInv : ScanInvariant a origin initial current start finish cursor available)
    (flags : ScanFlags initial current) (initialBounds : initial.depth ≤ start ∧ initial.base ≤ start)
    (inside : cursor < finish)
    (input : Inputs c [("c@1484",.bits .w8 byte),("begin@1610",u64 cursor),("i@1393",u64 cursor),("end@1289",u64 finish),
      ("bad_col@1360",u32 (cursor-initial.base+1))])
    (header : LoopScope a s cursor finish) (fields : FieldsAgree s.context current)
    (badRead : s.context.read "bad_col" = .ok (Val.nat .u32 (cursor-initial.base+1)))
    (beginRead : machineRead s.context s.loans "begin" = .ok (Val.nat .size cursor))
    (byteRead : machineRead s.context s.loans "c" = .ok (Val.nat .u8 byte.toNat))
    (tokensRead : machineRead s.context s.loans "toks" = .ok (.buffer (Simple.tokenBuffer a)))
    (free : s.context.reservations.any (fun r => r.1 == "toks") = false)
    (shared : SharedStateAgree scanLineFn c.frame c.state s.context)
    (byteValue : byteAt a c.state.mem cursor = byte.toNat) :
    ∃ vendor t, Checked lexerS3 a vendorCode c .normal [] t ∧ t.frame=c.frame ∧ t.callers=c.callers ∧
      Prefix fullLayouts fullProgram vendorPrelude s .normal (vendorFinal s vendor) ∧
      RouteReady a origin t (vendorFinal s vendor) initial current start finish cursor available vendor byte := by
  have inputs : Inputs c [("c@1484",.bits .w8 byte),("i@1393",u64 cursor),("end@1289",u64 finish)] := by
    intro pair member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl <;> exact input _ (by simp)
  obtain ⟨vendor,t,checked,frame,callers,effect,body,afterShared,live,src,afterInputs,lower,upper⟩ :=
    vendor_prelude_joint callees a c s cursor finish byte live inv.1 inputs header.view header.cursor header.limit byteRead shared
      (by omega) inv.2.2.2.2.2.2.1
  have afterInv := invariant_of_alloc inv frame effect (fun _ member => List.mem_append_left _ member)
  have sourceEffect : LocalEffect ["vendor","kind"] s (vendorFinal s vendor) := vendor_source_effect
  have afterLoop : LoopScope a (vendorFinal s vendor) cursor finish :=
    (header.bind_aux (by decide) (by decide) (by decide) (by decide) (by decide)).bind_aux (by decide) (by decide) (by decide) (by decide) (by decide)
  have afterHeader : CursorScope a (vendorFinal s vendor) cursor finish :=
    ⟨afterLoop.view,afterLoop.cursor,afterLoop.limit,afterLoop.writeCursor,
      ⟨afterLoop.state,afterLoop.column,vendor_source_writable (header.locals "kind" (by decide))⟩,afterLoop.locals⟩
  have readyInput : Inputs t (routeInput byte cursor finish vendor (cursor-initial.base+1)) := by
    intro pair member
    simp only [routeInput,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl | rfl | rfl
    all_goals first
      | exact afterInputs ("vendor@1684",u64 vendor) (by simp)
      | (rw [frame]; exact (effect.params _ (by simp [vendorKeep,extra,Scan.scanKeep,Scan.scanReadonly])).trans (input _ (by simp)))
  refine ⟨vendor,t,checked,frame,callers,body,live,afterInv,originInv,flags,initialBounds,inside,upper,afterHeader,
    fields_local fields sourceEffect (by simp),
    (sourceEffect.reads "bad_col" (by simp)).trans badRead,
    (sourceEffect.machineRead (by simp : "begin" ∉ ["vendor","kind"])).trans beginRead,
    (sourceEffect.machineRead (by simp : "c" ∉ ["vendor","kind"])).trans byteRead,
    vendor_source_read (header.locals "vendor" (by decide)),
    (sourceEffect.machineRead (by simp : "toks" ∉ ["vendor","kind"])).trans tokensRead,?_,?_,readyInput,?_⟩
  · simpa only [sourceEffect.reservations] using free
  · simpa only [frame] using afterShared
  · simpa only [effect.memory] using byteValue

#print axioms vendor_context
end S6.ScanLine
