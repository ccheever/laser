import S4Shape.V2.RootMemory.InitialAssertions
import S4Shape.V2.RootMemory.StoreLockstep
import S4Shape.V2.Boundary

-- @ref LLP 0002.003#117-s3-the-generic-verified-lowering-proved — reuse the frozen initialization lookup for literal stores through equal root descriptors.
namespace S4Shape.V2.RootMemory.InitialLookup
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules.Symbolic (Sound)
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

theorem buffers_at_entry (pre : RootPre af c) : RootBuffers af c := by
  obtain ⟨_,m,valid,start⟩ := pre
  have canonical := RootSplit.Init.entry_config start
  rw [canonical]
  exact RootSplit.Init.buffers valid

theorem root_descriptors (entries : EntryPair LaserFragment.fn_935 shapeRoot visible c d) :
    ∀ name ∈ ["b","toks","refs","levels","saved"], c.frame.buffer name = d.frame.buffer name := by
  intro name member
  simp only [List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl
  · exact entries.buffers ⟨"b","u8",false⟩ (by decide +kernel)
  · exact entries.buffers ⟨"toks","Token",true⟩ (by decide +kernel)
  · exact entries.buffers ⟨"refs","Refusal",true⟩ (by decide +kernel)
  · exact entries.buffers ⟨"levels","Level",true⟩ (by decide +kernel)
  · exact entries.buffers ⟨"saved","Level",true⟩ (by decide +kernel)

theorem lengths {c d : Config} (buffers : RootBuffers af c)
    (descriptors : ∀ name ∈ ["b","toks","refs","levels","saved"], c.frame.buffer name = d.frame.buffer name)
    (name : Name) : Sound (RootSplit.Init.lengths af name) (eval d.frame d.state (.len name)) := by
  intro value success
  have source := RootSplit.Init.lengths_sound buffers name value success
  have supplied : name ∈ ["b","toks","refs","levels","saved"] := by
    unfold RootSplit.Init.lengths at success
    split at success <;> try simp_all
    split at success <;> try simp_all
    split at success <;> try simp_all
    split at success <;> simp_all
  simpa only [eval,← descriptors name supplied] using source

theorem lookup {c d : Config} (buffers : RootBuffers af c) (levels : c.frame.buffer "levels" = d.frame.buffer "levels") :
    StoreLookupSound shapeProgram af d.frame (RootSplit.Init.levelLookup af) := by
  have source := RootSplit.Init.level_lookup_sound buffers
  refine ⟨?_,?_,?_⟩
  · intro state buf idx field i b fld addr evaluated found
    have buffer : buf = "levels" := by
      unfold RootSplit.Init.levelLookup at found
      split at found
      · rename_i condition
        exact condition.1
      · contradiction
    subst buf
    cases value : eval d.frame state idx with
    | error message => simp [value,Bind.bind,Except.bind] at evaluated
    | ok v =>
      have nat : v.asNat = .ok i := by simpa only [value,Bind.bind,Except.bind] using evaluated
      have address := source.address state "levels" (.lit v) field i b fld addr
        (by simpa only [eval,Bind.bind,Except.bind,Pure.pure,Except.pure] using nat) found
      have values : Sound (eval c.frame state (.lit v)) (eval d.frame state idx) := by
        intro x hx
        have same : x = v := Except.ok.inj hx.symm
        subst x
        exact value
      exact StoreLockstep.write_address_sound (c := ⟨state,c.frame,[],[]⟩)
        (d := ⟨state,d.frame,[],[]⟩) "levels" field (.lit v) idx levels values _ address
  · intro state buf i field b fld addr site found
    simpa only [AccessAllowed,regions_eq] using source.allowed state buf i field b fld addr site found
  · intro state buf i field b fld addr v found typed
    simpa only [ImmutablePreserved,regions_eq] using source.immutable state buf i field b fld addr v found typed

#print axioms lengths
#print axioms lookup
end S4Shape.V2.RootMemory.InitialLookup
