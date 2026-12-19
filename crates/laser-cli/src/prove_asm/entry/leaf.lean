-- @ref LLP 0049.017.013.004#the-visit-contract
namespace Local

-- Separate execution over concrete W registers, with no expression
-- trees, no samples, and no access to the allowed clobber set.
def writeW (r : Inputs) (d : Nat) (v : Word) : Inputs :=
  fun j => if j = d then v else r j

def stepW (r : Inputs) : Instr → Option Inputs
  | .imm true d k => some (writeW r d (BitVec.ofNat 32 k))
  | .copy true d a => some (writeW r d (r a))
  | .offset true f d a k => some (writeW r d (operate f (r a) (BitVec.ofNat 32 k)))
  | .binary true f d a b => some (writeW r d (operate f (r a) (r b)))
  | _ => none

def Reflects (args samples : Inputs) (env : Env) (r : Inputs) :=
  ∀ j e, datum env j = some e → r j = e.eval args samples

def Keeps (writes : List Nat) (before after : Inputs) :=
  ∀ j, j ∉ writes → after j = before j

theorem update {args samples r : Inputs} {env : Env} {writes : List Nat} {d : Nat}
    (holds : Reflects args samples env r) (hd : d ∈ writes) (e : E) :
    Reflects args samples (assignReg env d (.data e)) (writeW r d (e.eval args samples)) ∧
    Keeps writes r (writeW r d (e.eval args samples)) := by
  constructor
  · intro j x hx
    by_cases h : j = d
    · subst j
      simp [datum,assignReg] at hx
      subst x
      simp [writeW]
    · rw [show writeW r d (e.eval args samples) j = r j by simp [writeW,h]]
      apply holds
      unfold datum assignReg at hx
      simp only [List.lookup,beq_eq_false_iff_ne.mpr h] at hx
      rw [lookupKept j _ (fun i => i != d) (by simp [h])] at hx
      exact hx
  · intro j hj
    have h : j ≠ d := by intro same; exact hj (same.symm ▸ hd)
    simp [writeW,h]

theorem stepCorrect {args samples r : Inputs} {env result : Env} {writes : List Nat}
    {op : Instr} (holds : Reflects args samples env r)
    (ok : dataStep writes env op = some result) :
    ∃ next, stepW r op = some next ∧ Reflects args samples result next ∧ Keeps writes r next := by
  unfold dataStep at ok
  dsimp only at ok
  split at ok <;> simp [Option.bind_eq_some_iff,guard] at ok
  · obtain ⟨⟨hd,_⟩,rfl⟩ := ok
    exact ⟨_,rfl,update holds hd (.lit _)⟩
  · obtain ⟨x,hx,⟨hd,_⟩,rfl⟩ := ok
    rw [stepW,holds _ _ hx]
    exact ⟨_,rfl,update holds hd x⟩
  · obtain ⟨x,hx,⟨hd,_⟩,rfl⟩ := ok
    rw [stepW,holds _ _ hx]
    exact ⟨_,rfl,update holds hd (.calc _ x (.lit _))⟩
  · obtain ⟨x,hx,y,hy,⟨hd,_⟩,rfl⟩ := ok
    rw [stepW,holds _ _ hx,holds _ _ hy]
    exact ⟨_,rfl,update holds hd (.calc _ x y)⟩

-- PC and LR count words from the beginning of the selected interval.
def executeLeaf (lr : Nat) (r : Inputs) : List Op → Option (Nat × Inputs)
  | [.arm (.basic .ret)] => some (lr,r)
  | .arm (.basic ins)::xs => do executeLeaf lr (← stepW r ins) xs
  | _ => none

theorem leafCorrect {args samples r : Inputs} {env result : Env} {writes : List Nat}
    {ops : List Op} (lr : Nat) (holds : Reflects args samples env r)
    (ok : leaf writes env ops = some result) :
    ∃ after, executeLeaf lr r ops = some (lr,after) ∧
      Reflects args samples result after ∧ Keeps writes r after := by
  induction ops generalizing r env with
  | nil => simp [leaf] at ok
  | cons op ops ih =>
    unfold leaf at ok
    unfold executeLeaf
    split at ok
    · simp only [Option.some.injEq] at ok
      subst result
      exact ⟨_,rfl,holds,fun _ _ => rfl⟩
    · simp only [Option.bind_eq_bind,Option.bind_eq_some_iff] at ok
      obtain ⟨e,h,rest⟩ := ok
      rename_i _ _ _ _ consEq
      cases consEq
      obtain ⟨r',step,holds',kept⟩ := stepCorrect holds h
      obtain ⟨r'',done,final,kept'⟩ := ih holds' rest
      simp_all only [Option.bind_eq_bind,Option.bind_some]
      exact ⟨_,rfl,final,fun j hj => (kept' j hj).trans (kept j hj)⟩
    · contradiction

def Realizes (code : List Op) (sub : Checked) :=
  ∀ (pc : Nat) (args r : Inputs), Reflects args (fun _ => 0) (formal sub.abi.inputs) r →
    ∃ after, executeLeaf (pc+1) r ((code.drop sub.abi.pc).take sub.cost) = some (pc+1,after) ∧
      after sub.abi.output = sub.summary.result.eval args (fun _ => 0) ∧
      Keeps sub.abi.writes r after

theorem contractsSound {code : List Op} {writes : List Nat} {procs : List Convention}
    {subs : List Checked} (ok : contracts code writes procs = some subs) :
    ∀ sub ∈ subs, Realizes code sub := by
  induction procs generalizing subs with
  | nil => simp [contracts] at ok; subst subs; simp
  | cons c cs ih =>
    simp [contracts,guard,Option.bind_eq_some_iff] at ok
    obtain ⟨_,_,checked,_,result,_,rest,rfl⟩ := ok
    intro sub h
    rcases List.mem_cons.mp h with rfl | tail
    · intro pc args r holds
      obtain ⟨after,done,values,kept⟩ := leafCorrect (pc+1) holds checked
      exact ⟨after,done,values _ _ result,kept⟩
    · exact ih rest sub tail

end Local
