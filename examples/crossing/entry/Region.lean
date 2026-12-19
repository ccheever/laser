-- @ref LLP 0049.017.011#moving-data-across-branches
import Fragment

namespace ArmBlock.Region
open Laser.Portable
set_option maxRecDepth 4096
set_option maxHeartbeats 2400000

-- A port names the target continuation for an original program point.
-- Each original point must identify one continuation. Multiple
-- original points can share the same target.
abbrev Ports := List (Nat × Nat)
abbrev Post := Nat → State → Writes → Prop
abbrev MapPC := Nat → Option Nat

def source (ps : Ports) (i : Nat) := ps.lookup i
def target (ps : Ports) (j : Nat) :=
  if ps.any (fun p => p.2 == j) then some j else none

def resume (port : MapPC) (go : Nat → State → Prop) (i : Nat) (s : State)
    (post : Post) : Prop :=
  match port i with
  | some j => post j s []
  | none => go i s

-- Execute at least one instruction before consulting the port map.
-- Exhaustion is favorable to the SOURCE and adverse to the TARGET.
-- Thus matching timeouts can never discharge a refinement.
def path (timeout : Prop) (code : Path.Code) (port : MapPC) :
    Nat → Env → Nat → State → Post → Prop
  | 0, _, _, _, _ => timeout
  | fuel+1, e, i, s, post =>
    match code[i]?.join with
    | none => False
    | some op =>
      Path.step e i s (fun m k t w =>
        let after : Post := fun q u tail => post q u (w++tail)
        resume port (fun p v => path timeout code port fuel m p v after) k t after) op

abbrev walk (timeout : Prop) (ws : Words) := path timeout (Path.decodeAll ws)

-- All initial states, all environments, all continuations. An accepted
-- block cannot introduce a fault or hide a different sequence of writes.
def Refines (l r : Words) (ps : Ports) (i j n m : Nat) :=
  ∀ (e : Env) (s : State) (post : Post),
    walk True l (source ps) n e i s post → walk False r (target ps) m e j s post

-- Every port, including a possible endpoint, must account for any
-- departure. A run can visit a port many times before stopping there.
def Valid (l r : Words) (ps : Ports) :=
  (ps.map Prod.fst).Nodup ∧ ∀ i j, source ps i = some j →
    (∀ op, fetch l i = some op → Fragment.stopped i op) ∨
    ∃ n m, Refines l r ps i j n m

variable {l r : Words} {ps : Ports} {e : Env} {i j k q n : Nat} {s t u : State} {w : Writes}

def tail (r : Words) (q : Nat) (u : State) (e : Env) (w : Writes) : Post :=
  fun j s v => ∃ rest, w = v ++ rest ∧ Edit.Runs r (Edit.replay e v) j s rest q u

theorem realize {post : Post} (h : walk False r (target ps) n e i s post) :
    ∃ v j t, Edit.Runs r e i s v j t ∧ post j t v := by
  induction n generalizing e i s post with
  | zero => exact False.elim h
  | succ n ih =>
    rw [walk,path,Path.lookup] at h
    cases f : fetch r i with
    | none => rw [f] at h; contradiction
    | some op =>
      rw [f] at h
      obtain ⟨k,y,a,before,next⟩ := Path.consume f h
      by_cases yes : ps.any (fun p => p.2 == k) = true
      · exact ⟨_,_,_,before,by simpa only [resume,target,yes,ite_true,List.append_nil] using next⟩
      simp only [resume,target,ite_eq_right yes] at next
      obtain ⟨v,j,t,rest,done⟩ := ih next
      exact ⟨_,_,_,before.thenRun rest,done⟩

theorem continueAt {m} (valid : Valid l r ps)
    (go : ∀ n, walk True l (source ps) n e i s (tail r q u e w)) :
    resume (source ps) (fun p v => walk True l (source ps) m e p v (tail r q u e w))
      i s (tail r q u e w) := by
  unfold resume
  split
  · rename_i j port
    rcases valid.2 i j port with endAt|⟨n,b,refine⟩
    · exfalso
      have must := go 1
      rw [walk,path,Path.lookup] at must
      cases h : fetch l i with
      | none => rw [h] at must; contradiction
      | some op =>
        obtain ⟨noEdit,noStep⟩ := endAt op h e s
        simp only [h,Path.step,noEdit,Path.ordinary,noStep] at must
    obtain ⟨v,p,t,before,rest,rfl,after⟩ := realize (refine e s _ (go n))
    exact ⟨_,rfl,before.thenRun after⟩
  · exact go m

theorem extend (v : Writes) :
    (fun p t x => tail r q u e (v++w) p t (v++x)) =
    tail r q u (Edit.replay e v) w := by
  funext p t x
  simp only [tail,List.append_assoc,List.append_cancel_left_eq,Edit.replay_append]

theorem cons (a : Nat × Nat) :
    (fun p t x => tail r q u e (a::w) p t ([a]++x)) =
    tail r q u (Edit.replay e [a]) w :=
  extend (w:=w) [a]

-- Induction on the old finite run is the ranking argument. A local
-- entry may be reused any number of times, including on a back edge.
theorem transfer (valid : Valid l r ps)
    (start : source ps i = some j) (finish : source ps k = some q)
    (run : Edit.Runs l e i s w k u) : Edit.Runs r e j s w q u := by
  suffices all : ∀ n, resume (source ps)
      (fun p v => walk True l (source ps) n e p v (tail r q u e w))
      i s (tail r q u e w) by
    have h := all 0
    simp only [resume,start,tail,List.nil_append] at h
    obtain ⟨_,rfl,h⟩ := h
    exact h
  clear start
  induction run with
  | same =>
    intro n
    simp only [resume,finish]
    exact ⟨[],rfl,.same⟩
  | plain f step _ ih =>
    intro m
    apply continueAt valid
    rintro (_|n)
    · trivial
    simp only [walk,path,Path.lookup,f,Path.step,Path.noChange step,Path.ordinary,
      step,List.nil_append]
    exact ih finish n
  | store f empty addr align bound _ ih
  | storeW f empty addr align bound _ ih =>
    intro m
    apply continueAt valid
    rintro (_|n)
    · trivial
    simp only [walk,path,Path.lookup,f,Path.step,Path.change,addr]
    refine ⟨empty,align,bound,?_⟩
    rw [extend]
    exact ih finish n
  | storeAt f empty addr ne align bound _ ih =>
    intro m
    apply continueAt valid
    rintro (_|n)
    · trivial
    simp only [walk,path,Path.lookup,f,Path.step,Path.change,addr,ite_eq_right ne]
    refine ⟨empty,align,bound,?_⟩
    rw [cons]
    exact ih finish n
  | storePost f empty align bound _ ih =>
    intro m
    apply continueAt valid
    rintro (_|n)
    · trivial
    simp only [walk,path,Path.lookup,f,Path.step,Path.change]
    refine ⟨empty,align,bound,?_⟩
    rw [cons]
    exact ih finish n

-- A routine can have multiple normal and rejection exits. The
-- continuation map has to select a real return for each source RET.
def returns (l r : Words) (ps : Ports) :=
  (Path.returns l).all fun k =>
    match source ps k with
    | none => false
    | some q => decide (fetch r q = some .ret)

theorem atReturn (valid : Valid l r ps) (start : source ps i = some j)
    (ok : returns l r ps = true) (run : Edit.Runs l e i s w k u)
    (hit : fetch l k = some .ret) :
    ∃ q, Edit.Runs r e j s w q u ∧ fetch r q = some .ret := by
  have small : k < l.length := by
    apply Classical.byContradiction
    intro h
    simp [fetch,List.getElem?_eq_none (Nat.le_of_not_lt h)] at hit
  have member : k ∈ Path.returns l :=
    List.mem_filter.mpr ⟨List.mem_range.mpr small,decide_eq_true hit⟩
  have matched := List.all_eq_true.mp ok k member
  cases h : source ps k with
  | none => rw [h] at matched; contradiction
  | some q =>
    rw [h] at matched
    exact ⟨q,transfer valid start h run,of_decide_eq_true matched⟩

#print axioms atReturn
#print axioms transfer
end ArmBlock.Region
