-- @ref LLP 0049.017.014#chunk-contracts
import WireOps

namespace Wires
open O2.ISA Arm64
set_option maxHeartbeats 1800000

-- A proposal names a graph, including local branch destinations.
-- Every vertex must agree with the independently decoded word.
inductive Node where
  | effect (op : Op)
  | go (j : Nat)
  | fork (rev : Bool) (j : Nat)

def dist (i j : Nat) := uv (4*j) - uv (i*4)

theorem rel (i j : Nat) : uv (i*4) + dist i j = uv (j*4) := by
  rw [dist,Nat.mul_comm 4 j,BitVec.add_comm,BitVec.sub_add_cancel]

def Node.inst (i : Nat) : Node → Instr
  | .effect op => op.inst
  | .go j => .b (dist i j)
  | .fork rev j => .bCond (cc rev) (dist i j)

def Node.ok : Node → Bool
  | .effect op => op.allowed
  | _ => true

def Matches (w : List I) (p : List Node) :=
  ∀ i : Fin p.length, (p[i]).ok = true ∧ (w[i.val]?.bind decode) = some ((p[i]).inst i.val)

instance (w p) : Decidable (Matches w p) := by unfold Matches; infer_instance

theorem ordinary (n : Node) (i : Nat) : n.inst i ≠ .system false 0#16 := by
  cases n with
  | effect op => cases op <;> intro h <;> cases h
  | _ => intro h; cases h

variable {w : List I} {p : List Node} {i j k : Nat} {t s : K} {q : State}

theorem atNode (h : Matches w p) {n : Node} (get : p[i]? = some n) :
    n.ok = true ∧ CorrectAt w i (n.inst i) := by
  obtain ⟨small,rfl⟩ := List.getElem?_eq_some_iff.mp get
  obtain ⟨ok,dec⟩ := h ⟨i,small⟩
  refine ⟨ok,?_⟩
  change w[i]?.bind decode = _ at dec
  by_cases bound : i < w.length
  · rw [List.getElem?_eq_getElem bound] at dec
    exact ⟨bound,dec,ordinary _ _⟩
  simp [List.getElem?_eq_none (Nat.le_of_not_gt bound)] at dec

def yes (rev : Bool) (i j : Nat) := if rev then i+1 else j
def no (rev : Bool) (i j : Nat) := if rev then j else i+1

theorem forks {rev} (word : CorrectAt w i ((Node.fork rev j).inst i)) (h : Models s q t) :
    Leg w i t (some (if q.test s then yes rev i j else no rev i j)) t := by
  cases rev
  · have taken := branch (s:=t) _ (!t.flags.c) word (rel i j) (fun _ _ => rfl)
    simp only [h.flag] at taken
    exact taken
  have taken := branch (s:=t) _ t.flags.c word (rel i j) (fun _ _ => rfl)
  simp only [← h.flag]
  cases eq : t.flags.c <;> rw [eq] at taken <;> exact taken

-- Accept a graph only if all continuations reach the common cut.
-- Fuel limits search. Exhaustion is never evidence for an exit.
abbrev Output := R → V

def run (p : List Node) : Nat → Nat → State → Option Output
  | 0,_,_ => none
  | n+1,i,q =>
    if i = p.length then some q.reg else
    match p[i]? with
    | none => none
    | some (.go j) => run p n j q
    | some (.effect op) => run p n (i+1) (applyOp q op)
    | some (.fork rev j) => do
        let a ← run p n (yes rev i j) q
        let b ← run p n (no rev i j) q
        return fun d => pick q (a d) (b d)

def Reach (w : List I) (i : Nat) (t : K) (j : Nat) (u : K) :=
  (i = j ∧ t = u) ∨ Leg w i t (some j) u

theorem step {u v : K} (a : Leg w i t (some j) u) (b : Reach w j u k v)
    (mem : u.mem = t.mem) : Reach w i t k v := by
  rcases b with ⟨rfl,rfl⟩ | path
  · exact .inr a
  exact .inr (a.next path mem)

def Finish (w : List I) (i : Nat) (t : K) (j : Nat) (s : K) (r : Output) :=
  ∃ u, Reach w i t j u ∧ u.mem = s.mem ∧ u.sp = s.sp ∧ ∀ d, (r d).eval s = u.x d

theorem sound (matchWords : Matches w p) (n : Nat) (h : Models s q t)
    {r : Output} (done : run p n i q = some r) : Finish w i t p.length s r := by
  induction n generalizing i q t r with
  | zero => contradiction
  | succ n ih =>
    rw [run] at done
    split at done
    · next eq =>
      cases done
      exact ⟨t,.inl ⟨eq,rfl⟩,h.same,h.stack,h.regs⟩
    split at done
    · contradiction
    · next j get =>
      have word := (atNode matchWords get).2
      have edge := jump (s:=t) _ word (rel i j) (fun _ _ => rfl)
      obtain ⟨u,path,post⟩ := ih h done
      exact ⟨u,step edge path rfl,post⟩
    · next op get =>
      obtain ⟨allowed,word⟩ := atNode matchWords get
      obtain ⟨u,effect,next⟩ := works h op allowed
      obtain ⟨v,path,post⟩ := ih next done
      exact ⟨v,step (along word effect) path (next.same.trans h.same.symm),post⟩
    · next rev j get =>
      have edge := forks (atNode matchWords get).2 h
      cases a : run p n (yes rev i j) q with
      | none => rw [a] at done; contradiction
      | some u =>
        cases b : run p n (no rev i j) q with
        | none => rw [a,b] at done; contradiction
        | some v =>
          rw [a,b] at done
          cases done
          by_cases flag : q.test s
          · rw [ite_eq_left flag] at edge
            obtain ⟨z,path,mem,sp,regs⟩ := ih h a
            refine ⟨z,step edge path rfl,mem,sp,fun d => ?_⟩
            rw [chosen,ite_eq_left flag,regs]
          rw [ite_eq_right flag] at edge
          obtain ⟨z,path,mem,sp,regs⟩ := ih h b
          refine ⟨z,step edge path rfl,mem,sp,fun d => ?_⟩
          rw [chosen,ite_eq_right flag,regs]

#print axioms sound
end Wires
