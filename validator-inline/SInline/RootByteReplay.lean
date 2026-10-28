import SInline.RootCheckpoints

-- @ref LLP 0002.003#118-s4-the-route — compose actual inline prefixes with a completed replay, retaining public bytes and the root footprint.
namespace SInline.RootReplay
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape

structure Replayed (visible allowed : Addr → Prop) (frozen : Result) (d : Config) where
  fuel : Nat
  result : Result
  run : Showcase.FragmentV1.run inlineProgram fuel d = result
  outcome : result.outcome = frozen.outcome
  memory : PublicEqual visible frozen.config result.config
  bytes : ByteEffect allowed d.state result.config.state

def Replayed.prepend (prefix_ : RootPath.Prefix allowed c d)
    (tail : Replayed visible allowed frozen d) : Replayed visible allowed frozen c :=
  ⟨prefix_.count+tail.fuel,tail.result,(prefix_.path.run_eq tail.fuel).trans tail.run,
    tail.outcome,tail.memory,prefix_.bytes.trans tail.bytes⟩

end SInline.RootReplay
