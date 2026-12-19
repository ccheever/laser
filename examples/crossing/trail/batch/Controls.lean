-- @ref LLP 0049.017.011#replacing-the-writer
import ElmFeed
import FirFeed
import Alternatives
namespace Difference
open ArmBlock Laser.Portable Elm.Trail
set_option maxRecDepth 16384
set_option maxHeartbeats 5000000

-- The first pair writes 7, then pops it. The following pair overwrites
-- the vacated cell. The same final contents can hide a missing write.
def env : Env :=
  ⟨writer.origin, fun q => match q with
    | 4096 | 4100 => some 7
    | 4104 => some 9
    | 4108 => some 11
    | _ => none, 12288⟩
def regs : State :=
  ⟨fun i => [4096,4,8192,4,0,12288][i]?.getD 777, fun _ => ⟨1,2,3,4⟩,⟨true,false⟩,none⟩

def lastTwo : Writes := [(8192,9),(8196,11)]
def allThree : Writes := (8192,7)::lastTwo
def agreesWith (ws : Words) (w : Writes) :=
  Wide.checkWith (fun _ => true) ws (pack 4 2) w env 0 regs []

theorem history :
    run env.read 80 (initial regs.r writer.source.params 0) writer.source.body =
      prependWrites allThree (.value (pack 4 2)) ∧
    agreesWith writer.words allThree = true ∧
    agreesWith skipped allThree = false ∧ agreesWith skipped lastTwo = true ∧
    ∀ p, applyWrites env.read allThree p = applyWrites env.read lastTwo p := by
  refine ⟨by decide +kernel,by decide +kernel,by decide +kernel,by decide +kernel,?_⟩
  intro p
  by_cases same : p = 8192 <;> simp [allThree,lastTwo,applyWrites,update,same]

def again : Env := { env with origin := Fir.Trail.writer.origin }

theorem historyAgain :
    run again.read 80 (initial regs.r Fir.Trail.writer.source.params 0)
      Fir.Trail.writer.source.body = prependWrites allThree (.value (pack 4 2)) ∧
    Wide.checkWith (fun _ => true) Fir.Trail.writer.words (pack 4 2) allThree again 0 regs [] = true ∧
    Wide.checkWith (fun _ => true) skippedAgain (pack 4 2) allThree again 0 regs [] = false ∧
    Wide.checkWith (fun _ => true) skippedAgain (pack 4 2) lastTwo again 0 regs [] = true := by
  decide +kernel

#print axioms historyAgain
#print axioms history
end Difference
