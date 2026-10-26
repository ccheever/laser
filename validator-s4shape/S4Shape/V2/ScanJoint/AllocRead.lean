import S4Shape.V2.ScanJoint.State
import S4Shape.V2.ScanValues.LockstepReadEffect

-- @ref LLP 0002.003#118-s4-the-route — retain existing scan resources across actual allocating read-only helper calls.
namespace S4Shape.V2.ScanJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
variable {start : Nat}

theorem alloc_read_restrict (read : AllocReadEffect readonly frame s t)
    (names : ∀ name ∈ smaller, name ∈ readonly) : AllocReadEffect smaller frame s t :=
  ⟨read.grows,read.memory,read.initialized,read.outside,
    (fun name member => read.params name (names name member)),read.fresh,read.reads⟩

theorem invariant_alloc_read (inv : ScanInvariant a c initial current start finish cursor available)
    (frame : t.frame = c.frame) (read : AllocReadEffect readonly c.frame c.state t.state)
    (names : ∀ name ∈ Scan.scanKeep, name ∈ readonly) :
    ScanInvariant a t initial current start finish cursor available := by
  rcases inv with ⟨src,tokens,pool,bounded,ordered,upper,bound,nref,line,base,seen,depth,ntok,
    inputs,⟨badCol,badRead,lo,hi⟩,prefix_,credit,room,tail⟩
  have stateInputs : Inputs t (current.values "s@1319" ++ [("i@1393",u64 cursor)]) := by
    apply inputs.congr frame
    intro name value member
    rw [frame]
    apply read.params name
    apply names name
    simp only [LexState.values,List.mem_append,List.mem_cons,List.mem_nil_iff,or_false,Prod.mk.injEq] at member
    rcases member with (⟨rfl,_⟩ | ⟨rfl,_⟩ | ⟨rfl,_⟩ | ⟨rfl,_⟩ | ⟨rfl,_⟩ | ⟨rfl,_⟩ | ⟨rfl,_⟩ | ⟨rfl,_⟩) | ⟨rfl,_⟩
    all_goals simp [Scan.scanKeep,Scan.scanReadonly]
  have afterBad : Inputs t [("bad_col@1360",u32 badCol)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    rw [frame,read.params "bad_col@1360" (names _ (by simp [Scan.scanKeep,Scan.scanReadonly]))]
    exact badRead ("bad_col@1360",u32 badCol) (by simp)
  exact ⟨source_of_same_bytes src frame read.memory read.initialized,
    tokens_of_same_bytes tokens frame read.memory read.initialized,
    pool_of_same_bytes pool frame read.memory read.initialized,bounded,ordered,upper,bound,nref,line,base,seen,depth,ntok,
    stateInputs,⟨badCol,afterBad,lo,hi⟩,tokenPrefix_of_same_bytes prefix_ read.memory read.initialized,credit,room,tail⟩

#print axioms invariant_alloc_read
end S4Shape.V2.ScanJoint
