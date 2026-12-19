-- @ref LLP 0049.017.011#following-the-outer-call
import Final
namespace Native
open Dispatch Sequence ArmBlock ArmBlock.Link Laser.Portable Trail.Feed
set_option maxRecDepth 8192
set_option maxHeartbeats 4000000

-- Discharge every premise against both actual images. The input bank
-- holds six words or none. No cell in the output or trail is initialized.
def request (bad : Bool) : Request :=
  let xs := if bad then [] else first.input
  ⟨⟨4096,xs.length,8192,3⟩,if bad then 4 else 0,loadInput (fun _ => none) xs,16384,12288⟩

def registers (bad : Bool) (flag : Nat) : State :=
  let r := request bad
  {Sequence.start r.n 3 r.a.len with
    r := fun i => [4096,r.a.len+4294967296,8192,4294967299,r.n+4294967296,flag,12288][i]?.getD 32768}

theorem abi (bad : Bool) (flag : Nat) : (request bad).entry (registers bad flag) := by
  cases bad <;> simp [Request.entry,registers,request,Sequence.start,Sequence.first,ReturnLink,W,X]

def above (p : Provider) :=
  decide (16448 ≤ p.binding.caller.origin) &&
  p.binding.entries.all (fun a => 16448 ≤ a.origin)

theorem layout (bad : Bool) (p : Provider) (high : above p = true) :
    Placed (request bad) p body.origin := by
  let r := request bad
  have addr : 16448 ≤ body.origin := by decide +kernel
  obtain ⟨c,entries⟩ := Bool.and_eq_true _ _ |>.mp high
  have base := of_decide_eq_true c
  have after (a) (h : a ∈ p.binding.entries) : 16448 ≤ a.origin :=
    of_decide_eq_true (List.all_eq_true.mp entries a h)
  have limit (q n : Nat) (fits : q+n ≤ 16448) : freeOf p q n ∧ apart q n body.origin 64 :=
    ⟨⟨.inl (Nat.le_trans fits base),fun a h => .inl (Nat.le_trans fits (after a h))⟩,.inl (Nat.le_trans fits addr)⟩
  have len : r.a.len ≤ 6 := by cases bad <;> decide +revert
  have within : ∀ q v, r.m q = some v → q%4 = 0 ∧ q+4 ≤ 8192 := by
    intro q v ok
    simp only [r,request,loadInput] at ok
    split at ok
    · omega
    · contradiction
  have shape : Areas r.a := by
    change Areas ⟨4096,r.a.len,8192,3⟩
    refine ⟨by dsimp;omega,fun _ => ⟨by dsimp,by dsimp;omega⟩,
      fun _ => ⟨by dsimp,by dsimp;omega⟩,.inr (.inr (.inl (by dsimp;omega)))⟩
  have range (q : Nat) (h : r.area q) :
      q%4 = 0 ∧ (q+4 ≤ 16384 ∨ (16400 ≤ q ∧ q+4 ≤ 16448)) := by
    rcases h with ⟨v,mem⟩|buf|cell|cell|cell
    · have := within q v mem; omega
    · change 8192 ≤ q ∧ q%4 = 0 ∧ q+4 ≤ 8204 at buf; omega
    all_goals subst q; simp [Request.cell,r,request]
  refine ⟨by change 16384%16=0;decide,by change 16448 < _; decide,⟨by change 12288%8=0;decide,by change 12296 ≤ _;decide⟩,
    by change 8192 < _;decide,shape,
    ⟨.inl (show 8204 ≤ 16384 by decide),.inl (show 8204 ≤ 12288 by decide)⟩,
    ⟨.inl (show 4096+4*r.a.len ≤ 16384 by omega),.inl (show 4096+4*r.a.len ≤ 12288 by omega)⟩,
    .inl (show 12296 ≤ 16384 by decide), ?_,?_,?_,
    limit 16384 64 (by decide),limit 12288 8 (by decide),limit 8192 12 (by decide),by decide +kernel⟩
  · intro q x v
    exact .inl (Nat.le_trans (within q x v).2 (show 8192 ≤ 16384 by decide))
  · intro q h; have := range q h; exact .inl (by omega)
  change Separated _ _ 16384 16400 r.area
  refine ⟨by decide,by decide,(limit 16384 16 (by decide)).1.1,
    (limit 16384 16 (by decide)).1.2,?_⟩
  intro q h
  have range := range q h
  exact ⟨range.1,by omega,by unfold apart;omega,(limit q 4 (by omega)).1⟩

theorem prepared (bad : Bool) : room (request bad) :=
  ⟨layout bad _ (by decide +kernel),layout bad _ (by decide +kernel)⟩

theorem loaded : accessible (request false).a (request false).m 0 := by
  refine ⟨⟨by decide,by decide,?_⟩,by decide,by decide,fun _ h => by omega⟩
  intro j less
  change j < 6 at less
  change ∃ x, loadInput (fun _ => none) first.input (4096+4*j) = some x
  refine ⟨first.input[j]'less,?_⟩
  rw [loadInput,ite_eq_left (by omega),show (4096+4*j-4096)/4 = j by omega]
  exact List.getElem?_eq_getElem less

theorem both (flag : Nat) :
    (∃ t i j w k price, complete (request false) (Settle.provider flag) (registers false flag)
        body.origin left right w j price t ∧
      sourceAt (request false) flag w (Trail.pack i j) j price [k,3*j+5] ∧
      Trail.Ready 3 j (release (request false) t.mem) 8192) ∧
    (∃ t, complete (request true) (Settle.provider flag) (registers true flag)
        body.origin left right [] bad32 bad32 t) :=
  ⟨(execution (prepared false) (abi false flag) loaded).2.2.2,
   (rejection (prepared true) (abi true flag) (.inr (by decide))).2.2.2.1⟩

#print axioms both
end Native
