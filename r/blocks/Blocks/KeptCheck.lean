import Blocks.Kept
import Blocks.Checker
/-!
# The checker for blocks that keep something in registers

As in `Checker.lean` it runs everything from an unknown state, and now the registers are unknown, too. Two hints come with a block, and
nothing has to be believed about them: `pre` works out the registers that no block changes, and `keep` is what the author says about the
others. That both are true is asked after `enter` and after a block. In between they are known. `KeptSound.lean` has the proof.
-/
namespace Blocks
open Std.Tactic.BVDecide

variable {Γ : Sig}

structure Hints (Γ : Sig) where
  pre : List (Step Γ)
  keep : List (Nat × Ex Γ 1)                                         -- in each of so many lanes

/-! ## Rules that need no solver -/

def Ex.reads : Ex Γ w → List Nat
  | .lit _ | .var _ | .turn | .len _ => []
  | .tmp x => [x]
  | .bin _ a b | .eq a b | .lt a b | .cat a b | .mix _ _ a b => a.reads ++ b.reads
  | .pick c a b => c.reads ++ a.reads ++ b.reads
  | .cut _ _ a | .join a | .half _ a | .any _ a | .sum _ a | .first _ _ a => a.reads

/-- What these steps read before they write it. -/
def reads : List (Step Γ) → List Nat
  | [] => []
  | .tmp x _ e :: r => e.reads ++ (reads r).filter (· ≠ x)
  | .set on _ e :: r => on.reads ++ e.reads ++ reads r
  | _ :: r => reads r

/-- Does it work something out, and no more? -/
def Step.quiet : Step Γ → Bool | .tmp .. => true | _ => false
def Step.sets : Step Γ → Bool | .tmp .. | .set .. => true | _ => false
def Step.looks : Step Γ → Bool | .tmp .. | .load .. | .need .. => true | _ => false
def Step.keeps : Step Γ → Bool | .set .. => false | _ => true

/-- It can't stop, because what it looks at is there. -/
def Step.sure (reach : List (Nat × Nat)) : Step Γ → Bool
  | .load _ _ _ n p off _ | .store _ _ p n off _ => (reach.any fun x => x.1 = p ∧ off + n ≤ x.2)
  | .need .. => false
  | _ => true

/-- It leaves these registers and the memory alone. -/
def Step.spares (l : List Nat) : Step Γ → Bool
  | .tmp x .. | .load _ _ x .. => ¬ l.contains x
  | .store .. | .set .. => false
  | _ => true

/-- Until the last place where it may give up, a block changes nothing that `leave` reads: whoever gives up has nothing to undo. -/
def spare (reach : List (Nat × Nat)) (l : List Nat) : List (Step Γ) → Bool
  | [] => true
  | s :: r => spare reach l r && (r.all (Step.sure reach) || s.spares l)

def Kept.mark (a : Kept Γ) : Nat := a.base + a.count - 1

def Kept.shape (a : Kept Γ) (h : Hints Γ) : Bool :=
  0 < a.count && a.most < 2 ^ Γ.tmp a.mark && a.enter.all Step.looks && a.block.all Step.keeps && a.leave.all Step.sets && h.pre.all Step.quiet
    && spare a.reach (reads a.leave) a.block

/-! ## Questions -/

def Kept.unknown (a : Kept Γ) : Sy Γ :=
  { tmp := (List.range a.count).map fun j => ⟨a.base + j, Array.ofFn fun l : Fin 16 => .var (regAtom (a.base + j) l)⟩ }

def Kept.holds (a : Kept Γ) (s : Sy Γ) : Sy Γ :=
  { s with tmp := (List.range a.count).map fun j => ⟨a.base + j, Array.ofFn fun l : Fin 16 => lookTmp s.tmp (a.base + j) l⟩ }

def symRuns (calm : Bool) (j : Nat) (b : List (Step Γ)) (s : Sy Γ) : Sy Γ := b.foldl (Step.sym calm j) s

/-- Wrong if these differ. -/
def Q.apart (a b : V w) : List Q := if a = b then [] else [.differ a b]

def sameVars (s s' : Sy Γ) : List Q := (vars (s.var ++ s'.var)).flatMap fun x => Q.apart (lookVar s'.var x) (lookVar s.var x)
def sameMem (s s' : Sy Γ) : List Q := (cells (s.mem ++ s'.mem)).flatMap fun (q, c) =>
  if lookMem s'.mem q c = lookMem s.mem q c then [] else Q.bytes (lookMem s'.mem q c) (lookMem s.mem q c)

/-- After `j` turns: are the hints still true? -/
def Kept.stays (a : Kept Γ) (h : Hints Γ) (j : Nat) (s : Sy Γ) : List Q :=
  let p := symRuns true j h.pre s
  ((List.range a.count).flatMap fun x => (List.range 16).flatMap fun l => Q.apart (lookTmp s.tmp (a.base + x) l) (lookTmp p.tmp (a.base + x) l))
    ++ h.keep.flatMap fun (n, e) => (List.range n).map fun l => .not (Q.is (e.sym j s l))

/-- What a block may look at is there, and so is what comes before that. -/
def Kept.fitting (a : Kept Γ) (steps : List (Nat × Nat)) : Q :=
  .all ((steps.filter fun x => a.reach.any fun y => y.1 = x.1 ∧ x.2 ≤ y.2).eraseDups.map fun x => Q.is (fits x.1 x.2))

def Kept.enterQs (a : Kept Γ) (h : Hints Γ) : List Ask :=
  let e := symRuns false 0 a.enter a.unknown
  let c := a.holds (symRuns true 0 a.enter a.unknown)
  let known := Q.and (a.fitting (Blocks.reach 1 a.enter)) (Q.is e.go)
  (sameVars {} (symRuns true 0 a.leave c) ++ a.stays h 0 c ++ Q.apart (lookTmp c.tmp a.mark 0) (.const 0)).map fun q => ⟨known, q⟩

/-- Before a block, with what is known of the registers. How many blocks there were comes last, and so is learned first: the others may be about it. -/
def Kept.before (a : Kept Γ) (h : Hints Γ) : Sy Γ := a.holds (symRuns true 0 h.pre a.unknown)

def Kept.known (a : Kept Γ) (h : Hints Γ) (body : List (Step Γ)) : Q :=
  let s := a.before h
  .and (a.fitting (Blocks.reach 1 a.block ++ Blocks.reach a.k body))
    (.and (.all (h.keep.flatMap fun (n, e) => (List.range n).map fun l => Q.is (e.sym 0 s l)))
      (Q.is (.lt (lookTmp s.tmp a.mark 0) (.const (BitVec.ofNat _ a.most)))))

def Kept.blockQs (a : Kept Γ) (h : Hints Γ) (body : List (Step Γ)) : List Ask :=
  let s := a.before h
  let known := a.known h body
  let b := symRuns false 0 a.block s
  -- The plain loop starts where `leave` would lead from here.
  let p := symRuns true 0 a.leave s
  let ask (c : V 1) (q : Q) : Ask := ⟨Q.and known (Q.is c), q⟩
  let c := a.holds (symRuns true 0 a.block s)
  let (before, pc) := symTurns true body a.k 0 p
  let goes := before.zipIdx.map fun (s, j) => .not (Q.is (symSteps false j body s).go)
  let l := symRuns true a.k a.leave c
  let mark := Q.apart (lookTmp c.tmp a.mark 0) (.op .add (lookTmp s.tmp a.mark 0) (.const 1))
  let ret := if b.ret = .const 0 then [] else
    let p := (symTurns false body a.k 0 p).2
    [.not (Q.is p.ret), .differ p.value b.value] ++ sameMem b p
  (goes ++ (sameVars l pc ++ (sameMem l pc ++ (a.stays h a.k c ++ mark)))).map (ask b.go) ++ ret.map (ask b.ret)

/-- One list of certificates for each. **This is what has to be true before the machine code runs.** -/
def Kept.ok (a : Kept Γ) (h : Hints Γ) (body : List (Step Γ)) (enter block : List String) : Bool :=
  a.shape h && judgeAll (a.enterQs h) enter && judgeAll (a.blockQs h body) block

end Blocks
