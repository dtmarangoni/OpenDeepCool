# Phase 13: the releases' tracking file

This file records Phase 13's stages: the dates of each stage, and every bug found while a stage runs ([plan](../plans/phase-13-releases.plan.md), D7). The release steps themselves are in [docs/releasing.md](../../releasing.md).

It uses plain words and holds no machine data. A device is named by its role ("the GPU's temperature"), never by its driver or vendor (AGENTS.md rule 10; review P13-13). When someone else reports a bug, it arrives as a GitHub issue and also gets a row here that links to it.

## Stages

A stage lasts at least one month from its first release. It ends only when every bug found in it is fixed and has its test (PRD, Phase 13).

| Stage | Versions | First release | Earliest end | Ended | Releases |
|---|---|---|---|---|---|
| Alpha | `0.1.z` | - | - | - | - |
| Beta | `0.9.z` | - | - | - | - |
| 1.0 | `1.0.0` | - | - | - | - |

## Bugs

Each bug is fixed in this order:

1. a test that fails first;
2. the fix, in one commit;
3. a `Fixed` line under the changelog's `[Unreleased]`;
4. the next pre-release, shared with the other fixes ready at the same time (plan D16).

| # | Found | Stage | What happens | Reported by | Fix | Release |
|---|---|---|---|---|---|---|

No bugs yet.
