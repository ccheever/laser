import Layout.Dscan.SliceA.Policy
import Layout.Dscan.Slices
import SClean.InitialGhost

/-! [observed] Slice A exports exactly the frozen universal entry statement.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — preserve the canonical input, arbitrary entry state and fixed policy.
-/
namespace Layout.Dscan.SliceA
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem fixed_ghosts {c : Candidate} (e : Entry c) (base : Nat)
    (space : Space e.a base e.initial) (address : Addr) (fixed : FixedByte (input e.a base) address) :
    (state e.a base e.initial).initialized address = e.initial.initialized address := by
  obtain ⟨region,member,inside⟩ := fixed
  rw [fixed_list] at member
  change entryInitialized lexerS3 (input e.a base) address = _
  have ghost : e.initial.initialized = entryInitialized lexerS3 e.a := e.machine.2.1
  rw [ghost]
  rw [SClean.InitialGhost.initialized lexerS3 (input e.a base) _ (Contract.admitted e base space)
      region (by rw [fixed_list]; exact member) address inside,
    SClean.InitialGhost.initialized lexerS3 e.a e.memory e.contract region member address inside]
  rw [fixed_list]

def pairing {c : Candidate} (checked : check c = true) (e : Entry c)
    (base : Nat) (space : Space e.a base e.initial) : Pairing e := {
  a := input e.a base
  memory := (state e.a base e.initial).machine.mem
  initial := state e.a base e.initial
  contract := Contract.admitted e base space
  machine := machine e base
  artifact := artifact e base space
  fixed := rfl
  frames := rfl
  gp := rfl
  sp := rfl
  flags := rfl
  vectors := rfl
  bytes := by
    intro address fixed
    obtain ⟨region,member,inside⟩ := fixed
    rw [fixed_list] at member
    exact preserve space region member address inside
  ghosts := fixed_ghosts e base space
  policy := policy checked e base space
  keep := rfl
  slots := rfl
  oldPool := rfl
  newPool := rfl
  poolBytes := rfl
  pool := pool_bytes checked e base space
  poolGhosts := pool_ghosts checked e base space }

theorem proof : EntrySlice := by
  intro c checked e
  obtain ⟨base,space⟩ := fresh checked e
  exact ⟨pairing checked e base space⟩

#print axioms proof
end Layout.Dscan.SliceA
