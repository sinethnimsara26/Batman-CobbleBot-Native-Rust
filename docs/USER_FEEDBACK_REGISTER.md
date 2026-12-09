# User feedback, requests and remarks — chronological register

Established 2026-12-09 (Asia/Colombo). Companion: [FIX_STATUS.md](FIX_STATUS.md). This records what the user reported/requested, not whether a repair works. Preserve existing PT-01..07 IDs (PT01 etc. are task aliases).

## Mandatory intake
- Before task selection, capture every substantive project bug, request, clarification, correction, preference, acceptance/rejection, delivery problem or changed authorization/remark. Split independent issues into stable IDs; append dated follow-up events for repeats or changed instructions, not duplicate bug IDs. Routine bare continue may be summarized in the batch authorization/worklog; record genuinely new scope and conditions. Past multi-batch authorization is not perpetual.
- Record report/event date/time and timezone if known, capture date separately, source/chat title and locator, tested build/EXE SHA when known, stage/location/input, symptom and expected behavior, evidence metadata and task ID. Unknown remains unknown. Use faithful paraphrases or clearly labeled direct quotes. Do not publish private chat links, unrelated personal data, credentials or raw proprietary attachments. Never overwrite original report chronology; append corrections and reopen events.
- Separate direct user reports, inherited historical records, engineer findings and inference. A later report about another obstacle does not invalidate a prior fix. Positive remarks apply only to the build/scope actually accepted.
- On EVERY bounded batch read both feedback records, reconcile with live GitHub, AI_TASKS, AI_HANDOFF, RE/AUD; append new feedback if any and update status journal even when unchanged. Before lengthy work checkpoint substantive new intake; docs-only [skip ci] during active unrelated CI. No new runtime work simply because report was logged. Use historical chats/Notion for intent, Git and Actions for implementation. Preserve conflicts/uncertainty, ask only if material. Backfill missing history when discovered with original dates and provenance.

## Historical seed (captured 2026-12-09)

All entries below are paraphrases, not verbatim quotes. Sources: current project chat context and [pinned historical handoff](https://github.com/sinethnimsara26/Batman-CobbleBot-Native-Rust/blob/2ca440dfd43e2b17225666917bca17b42a8be5bd/docs/AI_HANDOFF.md), [tasks](https://github.com/sinethnimsara26/Batman-CobbleBot-Native-Rust/blob/2ca440dfd43e2b17225666917bca17b42a8be5bd/docs/AI_TASKS.md), [worklog](https://github.com/sinethnimsara26/Batman-CobbleBot-Native-Rust/blob/2ca440dfd43e2b17225666917bca17b42a8be5bd/docs/AI_WORKLOG.md), [research](https://github.com/sinethnimsara26/Batman-CobbleBot-Native-Rust/blob/2ca440dfd43e2b17225666917bca17b42a8be5bd/docs/REVERSE_ENGINEERING_RESEARCH_LEDGER.md), [audit](https://github.com/sinethnimsara26/Batman-CobbleBot-Native-Rust/blob/2ca440dfd43e2b17225666917bca17b42a8be5bd/docs/RUST_PURITY_AND_ENGINEERING_AUDIT.md). Notion archive search and Nov12 chat inspected; original attachment unavailable. Seed covers recoverable substantive reports/requests, not exhaustive old chat/attachment history. Approximate/unknown dates intentional, chronology by report not repair. Earlier durable project requirements remain in AGENTS.

| ID | Original report/event date | Kind | Feedback / expectation | Source / related task |
| --- | --- | --- | --- | --- |
| UF-001 | 2026-11-09 or earlier (approx.) | Bug | Missing pre-level story/call. | AI_WORKLOG early 1A recovery |
| UF-002 | 2026-11-09 | Design | Generic HUD font; match heavy condensed tutorial lettering, improve hierarchy/spacing. | HUD-01, screenshot in worklog |
| UF-003 | 2026-11-09 | Bug | Intro repeated black flicker. | INTRO-01..03; WIN-01 |
| UF-004 | 2026-11-09 or earlier (approx.) | Bug/request | Intro held near-black final screen; enter gameplay naturally without requiring SKIP. | INTRO-HUD-07/08; RE-20261109-009 |
| UF-005 | 2026-11-09–10 | Bug/design | Wide black HUD backing, text/icon proximity, weak numeric contrast/plain lettering. | HUD-REAL-01 onward; screenshot rejection |
| UF-006 | 2026-11-10 | Design | Batarang 20 digits too far apart; taller/tighter row and better contrast. | HUD-REAL-05A/B/C |
| UF-007 | 2026-11-10 | Bug | EXE unexpectedly started intro without deliberate Enter. | HUD-REAL-06A |
| UF-008 | 2026-11-10 | Design | Refine HUD icon size/height, SCORE spacing; later LIVES X 4 gap too wide. | HUD-REAL-06B/C; HUD-LIVES-GAP-01 |
| UF-009 | 2026-11-10 | Feature | F/Esc fullscreen toggle. | FS-QA-03; RE-20261110-016 onward |
| UF-010 | 2026-11-10–11 | Bug/remark | Focus/audio pause/resume and perceived lag; early feedback encouraging, not final approval. | AGENTS Batch05; AI_TASKS disposition |
| UF-011 | 2026-11-11 (approx.) | Feature | Recognizable source-art app/taskbar icon, embed and verify. | ICON-ART-06 / ICON-SHELL |
| UF-012 | 2026-11-11 | Acceptance/request | Level1A looks fine for now; full repo quality/security rescan, final-for-now EXE/source release and next-level planning. | AI_HANDOFF player decision; frozen SHA49e8fd343e4f37f045ba71f24fff0999211f0f11 |
| UF-013 | 2026-11-12 | Request | Fix another agent's animation/engineering findings before next feature batch. | Archived Fix Animation Frames turn1; attachment not exported; B09 repair |
| UF-014 | Before 2026-11-26 (unknown exact date) | Bug | Prior Level2A HUD obscuration. | AI_TASKS Nov26 queue; original report not recovered |
| PT-01 | 2026-11-26 19:12 +05:30 | Bug | Early goons let Batman pass through; body collision feels wrong. | User report; AUD-20261126-044; PT01 |
| PT-02 | 2026-11-26 19:12 +05:30 | Bug | Bikers even worse for pass-through/contact. | Same user report; PT02 |
| PT-03 | 2026-11-26 19:12 +05:30 | Bug | Enemy attacks too powerful. | Same user report; PT03 |
| PT-04 | 2026-11-26 19:12 +05:30 | Bug | Penguin health bar lingers; must vanish immediately when Penguin disappears. | Same user report; PT04 |
| PT-05 | 2026-11-26 19:12 +05:30 | Bug/request | Specific raised Level2B bar/podium barely reachable; make it easier. | Same report screenshot red alarm, 00:17, score3385; PT05 |
| PT-06 | 2026-11-26 19:12 +05:30 | Request | Extend playtest time to about ten minutes. | Same user report; PT06 |
| UF-015 | 2026-11-26 19:12 +05:30 | Remark | All other previously reported bugs still exist/remain due; don't forget them. | Same report; blanket warning |
| UF-016 | 2026-11-26 | Workflow | Develop directly in ChatGPT Chat; portable instructions recover latest Git state in new chats. | Write Project Instructions chat; AGENTS |
| UF-017 | 2026-12-01; repeated 2026-12-07 | Workflow remark/request | Progress too slow; requested multiple consecutive batches in those turns. | Batch biker findings / Process next batch chats |
| UF-018 | 2026-12-06 (chat start 16:52 +05:30) | Delivery/request | Finish blockers to playable Level2 with extended time; single EXE and copyable download-manager link; earlier link failed. | Recover Level 2 Fixes chat |
| PT-07 | 2026-12-06 (chat start 16:52 +05:30; exact message time unknown) | Bug | Both lifts at opposite approaches to yellow-glow room do not ascend, including alternate hall approach. | Recover Level 2 Fixes chat; two screenshots 08:05/07:37, score3115; tested PE SHA256 e75760bd0dff05f930db48bb25ce02359e024aa8d515d2a55cab6c499cb4b562 per forensic handoff |
| UF-019 | 2026-12-09 | Conditional authorization | Check result and do next batch only if passed; reiterated while PT02 CI active. | Current project chat |
| UF-020 | 2026-12-09 | Permanent workflow request | Record all project feedback, requests and remarks with correct chronology; maintain current fixed/open document updated per small batch. | Current user instruction |
| UF-021 | 2026-12-09 20:29 +05:30 | Workflow/delivery request | Frustrated by slow progress; explicitly authorizes consecutive batches until current issues are fixed and playable standalone EXE built. No acceptance of prior build. | Current project chat |

| PT-08 | 2026-12-09 22:31 +05:30 | Design | Penguin overhead health meter looks ugly; redesign to blend with character and surroundings. | Current chat, exact PE unknown |
| PT-09 | 2026-12-09 22:31 +05:30 | Bug observation / investigation | Indoor goons seem less aggressive than the first goon; user uncertain whether original game behaves that way. | Current chat, exact stages/PE unknown |
| UF-022 | 2026-12-09 22:31 +05:30 | Positive playtest / request | Finished the mission and it went generally alright; register remaining feedback and work on it. | Current chat; not blanket acceptance |

## Follow-up events (append only)

| Date | IDs | Follow-up | Evidence |
| --- | --- | --- | --- |
| 2026-12-06 | PT-06, UF-018 | Later screenshots show extended clock; user said earlier parts went okay but lifts blocked progress, not blanket approval. | Recover Level 2 Fixes chat; PT07 tested PE hash above. |
| 2026-12-06 | PT-07 | Repeated both lifts remain stationary including alternate hall approach. | Two screenshots, no actual motor/ownership trace. |
| 2026-12-09 | UF-019 | Repeated conditional check-and-continue during active CI. | Current conversation; no runtime change in those check turns. |

| 2026-12-09 20:13 +05:30 | UF-019 | Reiterated check result and do next bounded batch only if passed. | run48321531971 SUCCESS; previous diagnostics verified before strict500 correction; no new user complaint or acceptance. |

| 2026-12-09 20:29 +05:30 | UF-021 | Consecutive bounded batches authorized for this request; prioritize playable Windows build and actual open issues; prior CI still pending. | Current project chat |

| 2026-12-09 | UF-021 | User reiterated actual consecutive repair work, objecting to earlier docs-only stop; no new symptom or acceptance. | Current project chat |

| 2026-12-09 | UF-021, UF-018 | Renewed request for consecutive fixes and EXE; delivered actual c3841b0 standalone PE from successful run48337967264. No new playtest acceptance. | Current project chat |

| 2026-12-09 22:31 +05:30 | PT-04 | Reopened: bar still lingers for a split second after Penguin vanishes, despite previous repair. | Direct current human playtest; exact PE unknown; no screenshot/trace. |
| 2026-12-09 22:31 +05:30 | PT-08, PT-09, UF-022 | New aesthetic rejection, relative indoor aggression observation, and successful mission completion. | Direct current human playtest, capture date same; do not infer full acceptance. |

New intake template: event date/time; next unused UF-NNN or existing ID; type; faithful report; stage/build/evidence or unknown; direct vs inherited source; task link; capture date. Keep disposition in FIX_STATUS. No placeholder rows or reused IDs.
