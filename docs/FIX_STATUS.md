# Fix status — current truth and batch journal

Snapshot 2026-12-09 (Asia/Colombo). Canonical intake: [USER_FEEDBACK_REGISTER.md](USER_FEEDBACK_REGISTER.md). Technical authority: [AI_HANDOFF](AI_HANDOFF.md), [AI_TASKS](AI_TASKS.md), [AI_WORKLOG](AI_WORKLOG.md), [RE ledger](REVERSE_ENGINEERING_RESEARCH_LEDGER.md), [AUD ledger](RUST_PURITY_AND_ENGINEERING_AUDIT.md).

## Build boundary
- Draft [PR64](https://github.com/sinethnimsara26/Batman-CobbleBot-Native-Rust/pull/64), branch revive/level2-b32-e2e-qa-closeout-2026-11-14, base #63 a89d262a564f8c7f8cf4a565a017b66d4b50c6d0.
- Last verified runtime c9d21d96724847ea17e367b08dd27a7b8b13c8fd, [run48362871805](https://github.com/sinethnimsara26/Batman-CobbleBot-Native-Rust/actions/runs/48362871805),191/191,108 steps,HQ20. [EXE artifact16315347286](https://github.com/sinethnimsara26/Batman-CobbleBot-Native-Rust/actions/runs/48362871805/artifacts/16315347286) metadata verified nonexpired, PE bytes not independently checked; prior delivered 0b426b5 PE remains byte-verified.
- PT04/PT08, PT07 gates remain verified. PT09 counter fix 82c9fde6bb118315e6e20346991eadd977dfb296 / [run48372936405](https://github.com/sinethnimsara26/Batman-CobbleBot-Native-Rust/actions/runs/48372936405) IN_PROGRESS; 10 successful steps, Rebuild original Level 1A assets from SWF. Docs-only checkpoint follows; no new tested runtime.

## Disposition rules
OPEN = unresolved; PARTIAL = concrete progress, symptom not fully addressed; IMPLEMENTED-UNVERIFIED = code exists, gate pending; AUTO-VERIFIED (scoped) = specific behavior passed linked automated evidence, not human or original parity; USER-OBSERVED = specific observed fact; USER-ACCEPTED (limited) = explicit approval of identified scope/build; BLOCKED = named missing dependency; REOPENED/REGRESSION = new dated contrary evidence; ACTIVE POLICY = ongoing instruction. Keep all rows including verified ones. Never promote a diagnostic pass to gameplay repair. Evidence run IDs below cross-reference exact tested code, run links and test names in existing six records; use exact SHA/run for any new closure.

| ID | Current disposition | What has been done / evidence | Still open / acceptance / next |
| --- | --- | --- | --- |
| UF-001 | AUTO-VERIFIED (scoped) | Intro/story and audio event implementation, run42575731190; latest route green. | Physical sound/original timing unverified. |
| UF-002 | AUTO-VERIFIED (scoped) | Impact-style HQ theme; original 1x unchanged; HUD-REAL work. | Subjective design/source parity not individually certified. |
| UF-003 | AUTO-VERIFIED (scoped) | Sprite35 Stop prevents 15-frame pulses; run42583921359. | Original live A/B unverified; separate from terminal hold. |
| UF-004 | AUTO-VERIFIED (scoped) | One-tick terminal hold then gameplay; explicit 41-frame SKIP fade preserved; run42643894631. | User convenience, not proven source auto-route. |
| UF-005 | AUTO-VERIFIED (scoped) | HUD backing/contrast and alpha-mask gates, run42754990015/42758208024. | User aesthetic acceptance limited to later broad Level1A snapshot. |
| UF-006 | AUTO-VERIFIED (scoped) | Pitch, vertical stretch, outline; actual F8 multi-value no-overlap run42758208024. | Reopen only on new contrary evidence. |
| UF-007 | AUTO-VERIFIED (scoped) | Native held/fresh Enter probe run43176174200 and later GUI. | User machine recurrence not reported. |
| UF-008 | AUTO-VERIFIED (scoped) | 06B/C and Lives gap repairs in tasks; later HUD/alpha gates and frozen 1A. | Recover precise subtask evidence before redesign; subjective acceptance limited. |
| UF-009 | AUTO-VERIFIED (scoped) | Native F/Esc geometry/input run42838310455 and later GUI. | Physical mixed-monitor/DPI use unverified. |
| UF-010 | PARTIAL / BLOCKED | Focus logic automated; earlier user pause feedback encouraging. | Physical audio endpoint missing; post-refinement timing unmeasured. |
| UF-011 | AUTO-VERIFIED (scoped) | PE and Shell HICON pixel gate run42894745206. | Pinned taskbar cache/user visual verification pending. |
| UF-012 | USER-ACCEPTED (limited) | Frozen Level1A milestone run42936169736; audit/release history retained. | Not current Level2 acceptance or new release authorization; issue17 original A/B/audio/DPI open. |
| UF-013 | PARTIAL / HISTORICAL | B09 and follow-on repair records exist. | Recover individual audit findings from Git; attachment missing, do not assume all closed. |
| UF-014 | OPEN / EVIDENCE GAP | Historical issue retained. | Need exact symptom/build/screenshot and focused retest. |
| PT-01 | PARTIAL | 16 old close-crossing witnesses repaired; 48 matched controls zero live crossings. Latest PT01 rows unchanged run48316561334. | Original shape/callback order, broader encounters and human retest open. |
| PT-02 | PARTIAL / strict500 AUTO-VERIFIED (scoped) | run48328335643 188/188, all12 exact boundary cases match source, all six competing consumers and old diagnostics unchanged. | Exact shape, clip/callback lifecycle and cross-family consumption remain open; no human retest. |
| PT-03 | OPEN / PARTIAL REPAIRS | Source-backed proximity/retreat/Stand and no stacked same-tick damage in tested goons. Latest Bank Stand/Attack health90/85; Labs80/70, invincible100; cadence unchanged. | Damage complaint not solved. Original scheduler/shape unresolved; no speculative strength/global cooldown changes. |
| PT-04 | AUTO-VERIFIED (scoped; previously reopened) | Prior user recurrence 2026-12-09 22:31 retained; new defeat/zeroHP/Die/inactive guard passes full-frame both-mode tests run48357049456/190. | Human confirmation pending; deliberately hides on defeat before disappearance. |
| PT-05 | AUTO-VERIFIED (scoped) | Static right lava-room podium top y3627/floor3839, rise212 vs stock198; local -48 impulse only x7380..7694/feet y3833..3840. Landing/scope tests run45838507326/47102474421. | Human comfort unconfirmed; separate from PT07 lifts. No global jump/geometry change. |
| PT-06 | AUTO-VERIFIED + USER-OBSERVED (limited) | 600s/15000 simulation ticks, 10:00 both modes, exact expiry/reset/tutorial checks run45838507326/47102474421. Dec6 screenshots show 08:05/07:37. | Deliberate playtest deviation; retain until explicitly changed. |
| UF-015 | ACTIVE GUARD | Older issues separately retained. | Not a new individual reproduction or evidence later fixes regressed. |
| UF-016 | ACTIVE POLICY | Canonical Git recovery, eight-record extension. | No Codex delegation/stale-memory baseline. |
| UF-017 | ACTIVE PREFERENCE / SCOPED AUTH | Preserve efficiency and authorization by date. | Not permanent blanket multi-batch permission. |
| UF-018 | PARTIAL / latest EXE DELIVERED | c3841b0/run48337967264 actual standalone PE extracted/verified and provided in chat, native route integration green. | Fully unassisted playthrough, human acceptance and remaining damage issue open. |
| PT-07 | PARTIAL / boarding and complete ride AUTO-VERIFIED (scoped) | run48357049456 190/190; three ride ends including authored exit, seven guards passed; user completed mission unspecified build. | Exact human lift IDs/build and input-only route remain unverified. |
| UF-019 | ACTIVE CONDITIONAL AUTH | Repeated at 20:13 +05:30; run48321531971 verified SUCCESS before one bounded strict500 correction. | Recover new run before further gameplay work; no blanket multi-batch authorization. |
| UF-020 | IMPLEMENTED (DOCS) | Register + status, AGENTS/protocol extension. | Verify remote commit; future agents enforce every batch. |
| UF-021 | ACTIVE SCOPED MULTI-BATCH AUTH | User requests consecutive batches until current issues fixed and playable standalone EXE built. | Pending strict500 CI; prioritize PT07 and PT03 after gate, no claim of human acceptance. |

| PT-08 | AUTO-VERIFIED (scoped) | Compact 88x10 charcoal/crimson meter/no outer glow; full/half fill pixel bounds and render tracking tests run48357049456. | Real live meter screenshot and user aesthetic acceptance pending; campaign1C sample boss offscreen. |
| PT-09 | OPEN / diagnostic AUTO-VERIFIED (scoped); counter fix QA IN_PROGRESS | 72 cases all attack; source-backed counter fix pending. New source Idle comparison shows Bank900 vs Labs650 native flat threshold; original common strict400/400. | 91 offline static pairs (6 stage asymmetries), not real runtime tests. Recover counter CI then isolate early-wake asymmetry, preserve source stats. |
| UF-022 | USER-OBSERVED (limited) | User completed mission, generally alright; remaining complaints explicit. | Exact tested PE and exact route unknown; no global closure. |

## Priorities and protected repairs
- UF-021: prioritize actual playability; current scoped lift repair verified, follow-up shaft clearance implementation pending. Latest single EXE delivered. No claim of full unassisted playthrough.
- P0 PT-07: lower approach boarding auto-verified, central shaft qualifier implemented-unverified. Human upper exit/route remains open. PT05/06 prior repairs protected; PT04 reopened.
- Next runnable task: recover active run48372936405 code 82c9fde6bb118315e6e20346991eadd977dfb296; expect192 tests,72 aggression summaries,16 counter rows. Then use original Idle evidence for bounded common wake policy repair, with long-distance and existing organic/campaign gates.
- PT-03 excessive damage and PT01/02 shape/timing remain open. Prior 2A HUD and physical audio remain tracked. No merge/release/Level3A or force-push without authorization.

## Batch journal (append every bounded batch, even no changes)
| Date / batch | Intake | Changed IDs / old → new | Exact code / CI | Blockers / next |
| --- | --- | --- | --- | --- |
| 2026-12-09 / tracking bootstrap | 27 IDs (20 UF +7 PT); historical seed bounded by available evidence | Initial dispositions; no gameplay status promoted | b05c2cb2658af2206f1f600ef74d6611077a25af / [run48316561334](https://github.com/sinethnimsara26/Batman-CobbleBot-Native-Rust/actions/runs/48316561334); pending b35e58924e014a6cfc3ee221a1d34ff11f5bd707 / [run48321531971](https://github.com/sinethnimsara26/Batman-CobbleBot-Native-Rust/actions/runs/48321531971) | Recover pending run; PT07 real trace absent; historical gaps retained |

| 2026-12-09 / PT02 strict500 | UF-019 repeated, no new complaint | PT-02 partial → strict500 implemented-unverified; diagnostic verified; UF-019 fulfilled for prior run | b35e58924e014a6cfc3ee221a1d34ff11f5bd707 / [run48321531971](https://github.com/sinethnimsara26/Batman-CobbleBot-Native-Rust/actions/runs/48321531971) 188/188; a349edd7fb228fce1599167ac6b7f90e469a7bd0 / [run48328335643](https://github.com/sinethnimsara26/Batman-CobbleBot-Native-Rust/actions/runs/48328335643) IN_PROGRESS | PT07 actual trace absent; PT03 damage open; physical audio blocked; recover new CI |

| 2026-12-09 / UF-021 recovery | UF-021 | New scoped authorization; no gameplay status promoted; PT07 QA gap confirmed statically | a349edd / [run48328335643](https://github.com/sinethnimsara26/Batman-CobbleBot-Native-Rust/actions/runs/48328335643) IN_PROGRESS | P0 route reproduction after pending CI; last verified b35e589/188; no new EXE |

| 2026-12-09 / strict500 closeout + PT07 grounded entry | UF-021 repeated | PT02 strict500 → scoped auto-verified; PT07 P0 → localized candidate implemented-unverified | a349edd/run48328335643 SUCCESS 188/188; new code+records HEAD pending normal Windows CI | PT07 runtime, human trace/full route; PT03 damage remains open |

| 2026-12-09 / PT07 boarding closeout + shaft entry | UF-021, UF-018 | PT07 scoped boarding verified; new gap-only shaft clearance implemented-unverified; actual EXE delivered | c3841b0/run48337967264 SUCCESS 190/190; new HEAD pending Windows | actual human route, new complete ride fixture, PT03 damage open |

| 2026-12-09 22:31 / PT04+PT08 meter candidate | PT04 recurrence, PT08, PT09, UF022 | PT04 reopened then implemented-unverified; PT08 candidate; PT09 open; mission completion limited human evidence | 363fc428259c5095068911cf9e7d7a84d98da63a/[run48342810383](https://github.com/sinethnimsara26/Batman-CobbleBot-Native-Rust/actions/runs/48342810383) SUCCESS job status; new HEAD pending Windows | New meter visual/runtime and indoor aggression investigation; no blanket route acceptance |

| 2026-12-09 / PT04+PT08 closeout and PT09 diagnostic | No new feedback; bare continue | PT04/PT08 scoped auto-verified, PT07 complete ride scoped verified, PT09 diagnostic implemented-unverified | 0b426b5e4962ab34e1c83a61a46922361ac840db/[run48357049456](https://github.com/sinethnimsara26/Batman-CobbleBot-Native-Rust/actions/runs/48357049456) SUCCESS 190/190; new HEAD pending Windows | Meter live visual/human acceptance and aggression source/runtime diagnosis open |

| 2026-12-09 / PT09 diagnostic closeout + blocked counter | No new feedback; bare continue | 72 matched cases scoped auto-verified; source movement counter fix implemented-unverified | c9d21d96724847ea17e367b08dd27a7b8b13c8fd/[run48362871805](https://github.com/sinethnimsara26/Batman-CobbleBot-Native-Rust/actions/runs/48362871805) SUCCESS 191/191; new HEAD pending Windows | Actual user's indoor encounter, live parity and downstream counter effects open |

| 2026-12-09 / PT09 Idle activation source audit | No new feedback; bare continue | Counter CI active; static source/91-pair boundary comparison confirms native-only Bank advantage | 82c9fde6bb118315e6e20346991eadd977dfb296/[run48372936405](https://github.com/sinethnimsara26/Batman-CobbleBot-Native-Rust/actions/runs/48372936405) IN_PROGRESS; previous verified c9d21d9/run48362871805 | No code change; recover active CI before wake repair |

Each batch refresh snapshot/build boundary; update affected rows only on evidence; append journal with intake IDs or none, old→new or reviewed/no change, exact code/run/test evidence or N/A. Maintain unique matching IDs across both files, no orphaned rows. Preserve earlier closure evidence when reopened; append new report event. Check handoff/tasks agree, verify remote commit; interrupted work recovers live state and reconciles first. Mandatory for verification-only and docs-only batches too.
