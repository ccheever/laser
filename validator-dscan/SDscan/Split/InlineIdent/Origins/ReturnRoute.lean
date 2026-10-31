import SDscan.Split.InlineIdent.Origins.Route

/-! [inferred] The return graph uses the actual restored LR origin.
-- @ref LLP 0002.003#34-producers — exclude a root return from any further located source prefix.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def originExpectedReturn (context : List Nat) : OriginAtom :=
  match context.reverse with
  | [] => .host
  | call::_ => .code (4*(call+1))

theorem origin_return_value (a : EntryInput) (host : Addr) (number : Nat) (facts : OriginState)
    (node : OriginNodeFacts number facts) (s : FragmentV1Machine.State) (holds : facts.Holds a host s)
    (r : Reg) (returned : Bool) (actual : SShape.Certificate.target (originRow number).index = .branchReg r returned) :
    r = 30 ∧ returned = true ∧ s.machine.readX r = (originExpectedReturn (originRow number).context).value a host := by
  have checked := node.returnCheck
  simp only [originReturnCheck,actual,Bool.and_eq_true] at checked
  have parts : r = 30 ∧ returned = true := of_decide_eq_true checked.1
  have value := origin_entails_sound a host (s.machine.readX r) (originGP facts r)
    (originAtom (originExpectedReturn (originRow number).context)) checked.2
    (origin_gp_holds a host facts s.machine ⟨holds.1,holds.2.1⟩ r)
  exact ⟨parts.1,parts.2,value.1 _ rfl⟩

theorem origin_return_choice (a : EntryInput) (host : Addr) (number : Nat) (facts : OriginState)
    (node : OriginNodeFacts number facts) (s : FragmentV1Machine.State) (holds : facts.Holds a host s)
    (r : Reg) (returned : Bool) (actual : SShape.Certificate.target (originRow number).index = .branchReg r returned)
    (contextBound : ∀ call ∈ (originRow number).context, call < 4359)
    (next : Nat) (nextBound : next < 4359)
    (nextPC : (Arm64.exec (.branchReg r returned) s.machine).pc = a.imageBase+BitVec.ofNat 64 (4*next))
    (outside : a.imageBase+BitVec.ofNat 64 (4*next) ≠ host) :
    (originNextFor (originRow number).context (originRow number).index (.branchReg r returned))[0]? =
      some ((originRow number).context.dropLast,next) := by
  have value := (origin_return_value a host number facts node s holds r returned actual).2.2
  cases reversed : (originRow number).context.reverse with
  | nil =>
    have target : s.machine.readX r = host := by simpa only [originExpectedReturn,reversed,OriginAtom.value] using value
    exact False.elim (outside (nextPC.symm.trans target))
  | cons call rest =>
    have member : call ∈ (originRow number).context := by
      have present : call ∈ (originRow number).context.reverse := by rw [reversed]; exact List.mem_cons_self ..
      exact List.mem_reverse.mp present
    have callBound := contextBound call member
    have target : s.machine.readX r = a.imageBase+BitVec.ofNat 64 (4*(call+1)) := by
      simpa only [originExpectedReturn,reversed,OriginAtom.value] using value
    have encoded : BitVec.ofNat 64 (4*(call+1)) = BitVec.ofNat 64 (4*next) := by
      change s.machine.readX r = _ at nextPC
      rw [target] at nextPC
      bv_omega
    have numeric := congrArg BitVec.toNat encoded
    simp only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (show 4*(call+1) < 2^64 by omega),
      Nat.mod_eq_of_lt (show 4*next < 2^64 by omega)] at numeric
    have equal : call+1 = next := by omega
    simp only [originNextFor,reversed,List.getElem?_cons_zero,equal]

#print axioms origin_return_choice
end SDscan.Split.InlineIdent
