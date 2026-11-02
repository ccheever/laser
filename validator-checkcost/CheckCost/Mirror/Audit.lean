import CheckCost.Mirror.Snapshots
import Validator.Lower.FragmentV1.CertificateLexerParts
import Lean

open Lean Meta
set_option maxRecDepth 10000
set_option maxHeartbeats 400000

-- [observed] Structural Expr equality, including every referenced constant.
run_meta do
  let constants := (← getEnv).constants
  unless (constants.find! `ConcreteCertificate.lowered00).type == (constants.find! `CheckCost.Mirror.lowered00).type do
    throwError "statement differs: lowered00"
  unless (constants.find! `ConcreteCertificate.lowered01).type == (constants.find! `CheckCost.Mirror.lowered01).type do
    throwError "statement differs: lowered01"
  unless (constants.find! `ConcreteCertificate.lowered02).type == (constants.find! `CheckCost.Mirror.lowered02).type do
    throwError "statement differs: lowered02"
  unless (constants.find! `ConcreteCertificate.lowered03).type == (constants.find! `CheckCost.Mirror.lowered03).type do
    throwError "statement differs: lowered03"
  unless (constants.find! `ConcreteCertificate.lowered04).type == (constants.find! `CheckCost.Mirror.lowered04).type do
    throwError "statement differs: lowered04"
  unless (constants.find! `ConcreteCertificate.lowered05).type == (constants.find! `CheckCost.Mirror.lowered05).type do
    throwError "statement differs: lowered05"
  unless (constants.find! `ConcreteCertificate.lowered06).type == (constants.find! `CheckCost.Mirror.lowered06).type do
    throwError "statement differs: lowered06"
  unless (constants.find! `ConcreteCertificate.lowered07).type == (constants.find! `CheckCost.Mirror.lowered07).type do
    throwError "statement differs: lowered07"
  unless (constants.find! `ConcreteCertificate.lowered08).type == (constants.find! `CheckCost.Mirror.lowered08).type do
    throwError "statement differs: lowered08"
  unless (constants.find! `ConcreteCertificate.lowered09).type == (constants.find! `CheckCost.Mirror.lowered09).type do
    throwError "statement differs: lowered09"
  unless (constants.find! `ConcreteCertificate.lowered10).type == (constants.find! `CheckCost.Mirror.lowered10).type do
    throwError "statement differs: lowered10"
  unless (constants.find! `ConcreteCertificate.lowered11).type == (constants.find! `CheckCost.Mirror.lowered11).type do
    throwError "statement differs: lowered11"
  unless (constants.find! `ConcreteCertificate.lowered12).type == (constants.find! `CheckCost.Mirror.lowered12).type do
    throwError "statement differs: lowered12"
  unless (constants.find! `ConcreteCertificate.lowered13).type == (constants.find! `CheckCost.Mirror.lowered13).type do
    throwError "statement differs: lowered13"
  unless (constants.find! `ConcreteCertificate.lowered14).type == (constants.find! `CheckCost.Mirror.lowered14).type do
    throwError "statement differs: lowered14"
  unless (constants.find! `ConcreteCertificate.lowered15).type == (constants.find! `CheckCost.Mirror.lowered15).type do
    throwError "statement differs: lowered15"
  unless (constants.find! `ConcreteCertificate.lowered16).type == (constants.find! `CheckCost.Mirror.lowered16).type do
    throwError "statement differs: lowered16"
  unless (constants.find! `ConcreteCertificate.lowered17).type == (constants.find! `CheckCost.Mirror.lowered17).type do
    throwError "statement differs: lowered17"
  logInfo "exact statement expression matches: 18"
