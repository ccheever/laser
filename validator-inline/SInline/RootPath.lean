import SInline.EntryProjection
import SInline.Ident.AtPrepare
import S4Shape.V2.RootJoint.Entry
import S4Shape.V2.RootJoint.Protection

/-!
[inferred] Retain one actual inlined prefix for values, public bytes and
protection. Descriptor authority is the existing program-parametric V2
invariant; only its finite body and entry instances change here.
-- @ref LLP 0002.003#118-s4-the-route — reuse joint protection instead of proving a second target execution.
-/
namespace SInline.RootPath
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.V2.RootJoint
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

 structure Prefix (allowed : Addr → Prop) (c t : Config) where
  count : Nat
  path : Steps inlineProgram count c t
  bytes : ByteEffect allowed c.state t.state

 def Prefix.trans (first : Prefix allowed c d) (last : Prefix allowed d t) : Prefix allowed c t :=
  ⟨first.count+last.count,first.path.trans last.path,first.bytes.trans last.bytes⟩

 theorem literal_buffer_syntax : inlineProgram.functions.all (fun fn => Authority.stmtSafe fn.body) = true := by
  decide +kernel
 theorem bodies_safe : Authority.BodiesSafe inlineProgram := by
  intro name fn lookup
  exact List.all_eq_true.mp literal_buffer_syntax fn
    (Lower.FragmentV1.Simulation.Frames.function_lookup inlineProgram name fn lookup).1

 theorem regions (a : EntryInput) : entryRegions inlineProgram a = entryRegions S4Shape.V2.shapeProgram a :=
   Ident.Primitive.interface.regions a |>.trans (S4Shape.V2.regions_eq a).symm

 theorem old_contract (contract : InputContract inlineProgram a memory) :
    InputContract S4Shape.V2.shapeProgram a memory := by
   rw [S4Shape.V2.input_contract_eq,←Ident.Primitive.interface.contract]
   exact contract

 theorem entry_invariant (af av : EntryInput) (c d : Config) (pre : S4Shape.RootPre af c)
    (entries : S4Shape.EntryPair LaserFragment.fn_935 inlineRoot (S4Shape.Public af) c d)
    (same : FragmentV1Machine.SameCaller lexerS3 af av c.state.mem d.state.mem)
    (contract : InputContract inlineProgram av d.state.mem)
    (pools : S4Shape.Callee.PoolsReady inlineProgram av d)
    (prepared : d.todo = [.stmt inlineRoot.body]) : Authority.Invariant inlineProgram av d := by
  have oldEntries := EntryProjection.root c d (S4Shape.Public af) entries
  have oldNamed := S4Shape.V2.RootJoint.entry_named af av c _ pre oldEntries same (old_contract contract) pools
  refine ⟨?_,?_,?_⟩
  · intro buffer member named
    have prior := oldNamed buffer member named
    simpa only [S4Shape.Callee.BufferAuthority,Program.layout,layouts_eq,S4Shape.V2.layouts_eq,regions] using prior
  · rw [prepared]
    intro task member
    have equal := List.mem_singleton.mp member
    subst task
    exact List.all_eq_true.mp literal_buffer_syntax inlineRoot (by simp [inlineProgram])
  · have empty := S4Shape.V2.RootMemory.root_callers_nil oldEntries.variantReady
    change d.callers = [] at empty
    rw [empty]
    simp

 theorem Prefix.protected (prefix_ : Prefix (rootWrites a) c t)
    (authority : Authority.Invariant inlineProgram a c)
    (contract : InputContract inlineProgram a memory) :
    Nonempty (S4Shape.Callee.Prefix inlineProgram a c t) ∧ Authority.Invariant inlineProgram a t := by
  obtain ⟨safe,after⟩ := Authority.steps bodies_safe prefix_.path authority
  have immutable := S4Shape.V2.RootJoint.immutable_of_bytes (old_contract contract) prefix_.bytes
  refine ⟨⟨⟨prefix_.count,prefix_.path,safe,?_⟩⟩,after⟩
  simpa only [ImmutablePreserved,regions] using immutable

#print axioms bodies_safe
#print axioms entry_invariant
#print axioms Prefix.protected
end SInline.RootPath
