-- @ref LLP 0049.017.013.000#revised-observation-boundary
import Base
namespace Laser.Entry.Flow

-- The adapter must use the original graph, including in the
-- commuting case. Preserve literal equality on an ordered call.
def Match (relaxed : Bool) (len : Nat) (x y : Option Answer) :=
  (relaxed = false → x = y) ∧ Commute.Equivalent len x y

theorem ordered {n x y} (h : Together n x y) : Match false n x y := by
  refine ⟨?_, Commute.conclude h (Commute.Same.refl _)⟩
  obtain ⟨_,hx,hy,_⟩ := h
  exact fun _ => hx.trans hy.symm

structure Leaf where
  relaxed : Bool
  ref : Wide → Cells → Option Answer
  impl : Wide → (Nat → Inputs) → Cells → Option Answer
  checked : ∀ r high m, Match relaxed (low r 1).toNat (ref r m) (impl r high m)

structure State where
  word : Nat → Word
  mem : Nat → Cells

def State.put (s : State) (d : Nat) (v : Word) : State :=
  {s with word := fun i => if i = d then v else s.word i}

def State.after (s : State) (d root : Nat) (a : Answer) : State :=
  {s.put d a.result with mem := fun i => if i = root then a.cells else s.mem i}

theorem frame (s : State) (d root : Nat) (a : Answer) (i : Nat) (hne : i ≠ root) :
    (s.after d root a).mem i = s.mem i := by simp [State.after,hne]

theorem sameState {s : State} {d root : Nat} {a b : Answer}
    (h : Commute.Same (some a) (some b)) : s.after d root a = s.after d root b := by
  cases h
  rfl

structure Observation where
  callee : Nat
  root : Nat
  extent : Word
  arg : Word
  answer : Answer

abbrev Library := Nat → Leaf
inductive History (lib : Library) : List Observation → List Observation → Prop
  | nil : History lib [] []
  | cons {id root len arg a b xs ys}
    (visit : Match (lib id).relaxed len.toNat (some a) (some b))
    (later : History lib xs ys) :
    History lib (⟨id,root,len,arg,a⟩ :: xs) (⟨id,root,len,arg,b⟩ :: ys)

structure Output where
  state : State
  result : Word
  log : List Observation

def recordVisit (id root : Nat) (len arg : Word) (a : Answer) (out : Output) : Output :=
  {out with log := ⟨id,root,len,arg,a⟩ :: out.log}

def Agrees (lib : Library) (x y : Option Output) :=
  ∃ s r xs ys, x = some ⟨s,r,xs⟩ ∧ y = some ⟨s,r,ys⟩ ∧ History lib xs ys

-- @ref LLP 0049.017.013.001#revised-plan-comparison
inductive Node where
  | finish (result : Nat)
  | copy (dst src next : Nat)
  | branch (flag onZero other : Nat)
  | call (dst id root arg next : Nat)
  deriving DecidableEq

def Node.lower (i : Nat) : Node → Bool
  | .finish .. => true
  | .copy _ _ j | .call _ _ _ _ j => decide (j < i)
  | .branch _ j k => decide (j < i ∧ k < i)

def Node.place (f : Nat → Nat) : Node → Node
  | .finish r => .finish r
  | .copy d a j => .copy d a (f j)
  | .call d id root a j => .call d id root a (f j)
  | .branch x j k => .branch x (f j) (f k)

def Here (src dst : List Node) (f : Nat → Nat) (i : Nat) :=
  match src[i]? with
  | none => false
  | some node => node.lower i && decide (dst[f i]? = some (node.place f))

def located (p : List Nat) (i : Nat) := p[i]?.getD p.length

def valid (src dst : List Node) (p : List Nat) (entry : Nat) :=
  !src.isEmpty && src.length == dst.length && p.length == src.length &&
    decide p.Nodup && p.all (fun x => decide (x < dst.length)) &&
    located p (src.length-1) == entry &&
    (List.range src.length).all (Here src dst (located p))

abbrev High := Nat → Nat → Inputs
def args (len arg : Word) : Wide := fun i =>
  if i = 1 then len.setWidth 64 else if i = 2 then arg.setWidth 64 else 0

def run (lib : Library) (extent : Nat → Word) (high : High) (target : Bool)
    (code : List Node) : Nat → Nat → State → Option Output
  | 0, _, _ => none
  | fuel+1, pc, s => do
    let step := run lib extent high target code fuel
    match ← code[pc]? with
    | .finish r => return ⟨s,s.word r,[]⟩
    | .copy d a j => step j (s.put d (s.word a))
    | .branch x j k => step (if s.word x = 0 then j else k) s
    | .call d id root arg j =>
      let r := args (extent root) (s.word arg)
      let a ← if target then (lib id).impl r (high fuel) (s.mem root)
              else (lib id).ref r (s.mem root)
      return recordVisit id root (extent root) (s.word arg) a (← step j (s.after d root a))

theorem simulate (lib : Library) (extent : Nat → Word) (high : High)
    (src dst : List Node) (f : Nat → Nat)
    (all : ∀ i, i < src.length → Here src dst f i = true)
    (fuel i : Nat) (s : State) (inside : i < src.length) (enough : i < fuel) :
    Agrees lib (run lib extent high false src fuel i s) (run lib extent high true dst fuel (f i) s) := by
  induction fuel generalizing i s with
  | zero => omega
  | succ n ih =>
    have check := all i inside
    unfold Here at check
    cases atSrc : src[i]? with
    | none => simp [atSrc] at check
    | some op =>
      simp only [atSrc, Bool.and_eq_true, decide_eq_true_eq] at check
      obtain ⟨less,atDst⟩ := check
      cases op with
      | finish r =>
        simp only [Node.place] at atDst
        simp only [run,atSrc,atDst,Option.bind_eq_bind,Option.bind_some]
        exact ⟨s,s.word r,[],[],rfl,rfl,.nil⟩
      | copy d a j =>
        simp only [Node.lower,decide_eq_true_eq] at less
        simp only [Node.place] at atDst
        simp only [run,atSrc,atDst,Option.bind_eq_bind,Option.bind_some]
        exact ih j _ (by omega) (by omega)
      | branch x j k =>
        simp only [Node.lower,decide_eq_true_eq] at less
        simp only [Node.place] at atDst
        simp only [run,atSrc,atDst,Option.bind_eq_bind,Option.bind_some]
        split
        · exact ih j s (by omega) (by omega)
        · exact ih k s (by omega) (by omega)
      | call d id root arg j =>
        simp only [Node.lower,decide_eq_true_eq] at less
        simp only [Node.place] at atDst
        let r := args (extent root) (s.word arg)
        have good := (lib id).checked r (high n) (s.mem root)
        have slot : low r 1 = extent root := by simp [low,r,args]
        rw [slot] at good
        obtain ⟨a,ha,_⟩ := good.2.2.2 _ (List.mem_cons_self ..)
        obtain ⟨b,hb,_⟩ := good.2.2.2 _ (by exact List.mem_cons_of_mem _ (List.mem_cons_self ..))
        rw [ha,hb] at good
        have eq : s.after d root a = s.after d root b := sameState good.2.1
        obtain ⟨u,y,xs,ys,ex,ey,hist⟩ := ih j (s.after d root b) (by omega) (by omega)
        simp only [run,atSrc,atDst,Option.bind_eq_bind,Option.bind_some,Bool.false_eq_true,↓reduceIte]
        unfold r at ha hb
        simp only [ha,hb,Option.bind_some,eq,ex,ey]
        exact ⟨u,y,_,_,rfl,rfl,.cons good hist⟩

theorem application (src dst : List Node) (p : List Nat) (entry : Nat)
    (ok : valid src dst p entry = true) (lib : Library) (extent : Nat → Word)
    (high : High) (s : State) :
    Agrees lib (run lib extent high false src src.length (src.length-1) s)
      (run lib extent high true dst src.length entry s) := by
  simp only [valid,Bool.and_eq_true,beq_iff_eq] at ok
  obtain ⟨⟨⟨⟨⟨⟨hne,_⟩,_⟩,_⟩,_⟩,start⟩,checked⟩ := ok
  have positive : 0 < src.length := by cases src <;> simp_all <;> omega
  rw [← start]
  exact simulate lib extent high src dst (located p)
    (fun i hi => List.all_eq_true.mp checked i (List.mem_range.mpr hi))
    _ _ s (by omega) (by omega)

end Laser.Entry.Flow
