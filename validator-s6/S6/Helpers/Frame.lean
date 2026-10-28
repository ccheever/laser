import S6.Helpers.Memory
import S6.Helpers.Traps
import S6.FrameRefinement

-- @ref LLP 0002.003.001#8-the-s6-pilot — package frame's full checked segment and source scope observations.
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare Surface Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

def frameFinal (scope : Scope) (a : EntryInput) (index : Nat) (depth : BitVec 32) : Scope :=
  tokenStore (tokenStore (tokenStore (tokenStore scope a index "start" 0 depth)
    a index "end" 4 0) a index "line" 8 0) a index "col_kind" 12 0

theorem frame_scope_path (scope : Scope) (a : EntryInput) (index : Nat) (depth : BitVec 32)
    (buf : scope.context.buffer "toks" = .ok (tokenBuffer a))
    (indexRead : machineRead scope.context scope.loans "at" = .ok (Val.nat .size index))
    (depthRead : machineRead scope.context scope.loans "depth" = .ok (.scalar .u32 (.bits .w32 depth)))
    (hi : index < a.tokenCapacity) (nowrap : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64)
    (align : a.tokens.toNat % 4 = 0) :
    BodyPath fullLayouts fullProgram frame.body scope .normal (frameFinal scope a index depth) := by
  change BodyPath fullLayouts fullProgram [_,_,_,_] _ _ _
  apply token_store_scope_path (field := "start") (off := 0) (value := depth)
    (integer := ExprPath.var indexRead) (buf := buf) (hi := hi) (nowrap := nowrap) (align := align)
    (lookup := by rfl) (rhsPath := ExprPath.var depthRead)
  apply token_store_scope_path (field := "end") (off := 4) (value := 0)
    (integer := ExprPath.var (by simpa using indexRead)) (buf := by simpa using buf)
    (hi := hi) (nowrap := nowrap) (align := align) (lookup := by rfl) (rhsPath := ExprPath.num (by decide))
  apply token_store_scope_path (field := "line") (off := 8) (value := 0)
    (integer := ExprPath.var (by simpa using indexRead)) (buf := by simpa using buf)
    (hi := hi) (nowrap := nowrap) (align := align) (lookup := by rfl) (rhsPath := ExprPath.num (by decide))
  apply token_store_scope_path (field := "col_kind") (off := 12) (value := 0)
    (integer := ExprPath.var (by simpa using indexRead)) (buf := by simpa using buf)
    (hi := hi) (nowrap := nowrap) (align := align) (lookup := by rfl) (rhsPath := ExprPath.num (by decide))
  exact BodyPath.nil

theorem frame_scope_memory (mem : ir.mem = scope.context.heap.mem)
    (init : ir.initialized = scope.context.heap.initialized) :
    (frameModel a ir index depth).mem = (frameFinal scope a index depth).context.heap.mem ∧
    (frameModel a ir index depth).initialized = (frameFinal scope a index depth).context.heap.initialized := by
  constructor <;>
    simp only [frameModel,storeToken,storedState,recordAccess,State.markInitialized,
      frameFinal,tokenStore,tokenField,Ty.bytes,Width.bits,mem,init] <;> rfl

theorem frame_normal : Joint.Normal LaserFragment.fn_946 frame Joint.Entry.frame := by
  intro a c entry ready contract
  obtain ⟨committed,scratch,slots,index,depth,tokens,tail,lower,upper,prefixTokens,inputs,
    bufRead,indexRead,depthRead,mem,init⟩ := contract
  have hi : index < a.tokenCapacity := by have bound := tail.2.1; omega
  obtain ⟨last,checked,hframe,memory,initialized⟩ := frame_joint a c index depth ready tokens hi inputs
  obtain ⟨modelMem,modelInit⟩ := frame_scope_memory (a := a) (index := index) (depth := depth) mem init
  refine ⟨[],last,.unit,frameFinal entry a index depth,checked,hframe,
    segment_callers checked.segment,
    frame_scope_path entry a index depth (buffer_of_machine_read bufRead) indexRead depthRead hi
      (token_nowrap tokens) ((tokens.1.1.2.2.2.2.2.2.1 _ (tokenRegion_member a)).2.2),
    (fun _ => rfl),rfl,memory.trans modelMem,initialized.trans modelInit,?_⟩
  simp [InoutsAgree,LaserFragment.fn_946]

theorem frame_trap : Joint.Trap LaserFragment.fn_946 frame Joint.Entry.frame := Joint.trap_of_normal frame_normal

#print axioms frame_scope_path
#print axioms frame_scope_memory
#print axioms frame_normal
#print axioms frame_trap
end S6.Pilot
