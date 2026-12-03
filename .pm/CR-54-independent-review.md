# CR-54 independent review (work order W3)

| Field | Value |
|---|---|
| Artifact | CR54-IR-01, version 1.0 |
| Date | 2026-12-02 |
| Reviewer / stance | system-architect, fresh invocation, `[Review Board]`. Authored none of the subjects |
| Subjects (sha1, first 8) | CR draft `e7a2fab3`; requirement redline v0.1 `f3c36b68`; design delta v0.1 `f11b7bb1`; SA scope assessment (rename-order argument) `e58f4973` |
| Source state | Branch `wip/phase3-checkpoint-2026-12-02`, `b01458c`; uncommitted edits in `README.md`, `RELEASE_NOTES.md`, `docs/requirements.md` |
| Skills | architecture-governance. architecture-evaluation was not loaded; its lenses were applied from governance |
| Evidence tags | `[OBS]` read, `[RAN]` executed, `[INF]` inferred, `[UNV]` unverified |
| Not done | No cargo build or test. The two domain failures and the 864-case model count were not re-run. No code or controlled edit, tracker write, gate action or risk disposition |

`GATE-CR54-IR | blast 2, reversibility 1, novelty 0, regulatory 0, cost 1, data 2, coupling 2 = 8 (R1 by score) | project gate G2 (Brian) | lenses applied: data, operability, quality, evolution, simplicity`

## [Review Board]

## 1. Verdict

**READY WITH CONDITIONS.** Do not publish package 1 until conditions C1 to C6 (section 6) are applied to the `.pm` drafts. That is the one correction round. If they are not applied, read this verdict as REWORK.

| Part | State |
|---|---|
| c-c draw reply and replay (finding `.3.12.32`, option B) | Ready for Brian's G2 decision |
| Set-aside change (D-158) | Not ready for G2 until R01 and R02 are addressed |
| CR draft and requirement redline | Not ready for approval as written: R03 to R06 |

No Blocker. Six Major findings. The direction of Option A holds.

## 2. Findings

### FND-CR54-R01 | Major | Data, operability | D-158 moved set; delta 5.1, OP-W2-1

**Claim.** The moved set misses a file name that the product itself writes. Restore keeps the old database as `chess.db.pre-restore-<ms>`, with its `-wal` and `-shm`, and never deletes it.

| Evidence | Source |
|---|---|
| Restore creates the names | `[OBS]` `restore.rs` module comment and `link_aside` |
| With `chess.db` absent, any `chess.db*` name makes open answer `Missing` | `[OBS]` `datadir.rs` `has_traces_of_a_store` |
| `create_fresh` does not move them; widening to `chess.db.bak*` does not match them | `[OBS]` `fresh.rs` `candidates`; D-119 item 5 |
| They are not provenance traces for an empty database | `[OBS]` `datadir.rs` `data_traces`; D-137 |
| Result: a store that was ever restored and then loses `chess.db` cannot complete "start fresh"; every retry ends in `Missing` | `[INF]`, deterministic from the rows above; not run |
| Result: an empty `chess.db` beside only these copies opens as a first launch | `[INF]` |

The defect exists today and CR-54 did not introduce it. But the delta states it checked the moved set against the traces, treats the remaining class as hand-made names such as `chess.db.old`, and asks Brian to approve an exact set. The SA assessment and the redline also miss it. No mention of `pre-restore` was found in `docs/architecture.md` or the Store SDD `[RAN grep]`.

**Required action.** Add `chess.db.pre-restore-*` to the D-158 moved set. Decide whether it is also a provenance trace beside an empty database (that amends D-137 and changes redline assumption A-54-3). Build one V54-01 fixture with a real restore. If deferred instead, raise a Major finding and say in package 1 that "start fresh" fails for restored stores.

### FND-CR54-R02 | Major | Operability | D-158 step 2

**Claim.** Moving `store.id` first changes what recovery can do after an interruption, and no document says so. Restore reads `store.id` and fails with `Corrupt` when it is absent (`[OBS]` `restore.rs`, `Job::run`). Today `store.id` moves last, so a restore from an explicit backup path can still start on a split directory. Under D-158 every interrupted set-aside refuses restore; only a `create_fresh` retry works `[INF]`, not run.

Refusing may well be safer, because today's restore could run after the journals have already moved. It is still a behaviour change on a recovery command that the missing-store state offers. The delta lists "restore and import against split states" as not analyzed, and its App banner mentions only `CreateFreshStore`.

**Required action.** State this cost in D-158 and in the App §11.6 text. Add a check that restore on a split directory fails without changing anything. Say what next step the user is given (NFR-9). Check import the same way. Brian decides at G2.

### FND-CR54-R03 | Major | Governance, trace | CR draft section 4; redline 5.1 and 6

The supersession list is incomplete or inexact.

| # | Omission | Evidence | Correction |
|---|---|---|---|
| 1 | D-119 row says "rename order only". D-158 also amends item 5 (moved set) | Delta 5.1, 6.1 `[OBS]` | List items 5 and 7. Note that D-136 confirmed `create_fresh` as D-119 specifies it |
| 2 | Brian's Option A on finding `.3.81.8` (`chess-a0r.3.81.8.3`): the interrupted operation must "remain non-openable until safely resumed", with a marker as candidate. Not listed | Bead and `.pm/FIND-CR43-REV-03-human-disposition-2026-12-01.md` `[OBS]` | List it. Under D-158 the directory may open as new once nothing marking remains, and a retry does not resume the same archive |
| 3 | `chess-a0r.27` is "not touched", but an A8 override would supersede it | `[OBS]` | Say so in A8 |
| 4 | Redline 5.1 omits the Decision Log rows "Tracker CR-45 (B12)" and "Tracker CR-46 (B11)", which its new entry supersedes in part, and the CR-50 half of the "CR-49 and CR-50" row | `requirements.md` `[OBS]` | Add the rows (history kept) |
| 5 | Gate texts are stale: `chess-ama` and `chess-26s` still describe the legacy-compatible design. `chess-ama` also blocks `.3.12.28` and `.21.5`, so resolving it before they are closed would release superseded work | `bd show` `[OBS]` | Rewrite or annotate both gates and close the superseded tasks before G2 is resolved |
| 6 | Delta 6.4 does not annotate the Store SDD `missing-<date>/` layout row and its dated D-119 note, which describe the moved content | `[OBS]` | Add to 6.4 |

All other CR-45, CR-46, CR-49 to CR-52 and GATE-115 decisions found in the decision list are covered.

### FND-CR54-R04 | Major | Quality attributes | Restated DAT-8; V54-01; finding `.3.81.8`

**Claim.** The restated DAT-8 does not require the reorder, and V54-01 asks for results that no requirement states.

- With an empty `chess.db`, `store.id` is not marking data (D-137). The state {empty database, valid old `store.id`, leftover sidecars} therefore satisfies DAT-8. That is close to the `.3.81.8` reproduction, whose acceptance says a valid-`store.id` partial move is never accepted as first launch `[OBS]`, `[INF]`.
- The current `store.id`-last order appears to meet the restated sentence for the names it moves `[INF]`. It would fail V54-01's "new `store.id` differs" and "all original files identical" criteria, which have no requirement parent.

**Required action.** Either add one sentence to DAT-8 (for example: the store created after a set-aside shall not take the identity of the earlier store), or keep DAT-8 as written, trace both criteria to D-158 as design verification, and record that `.3.81.8` closes on the D-158 property. Use the shorter term definition from delta 6.6; the redline's "open of an uninterrupted data directory in the same state" is hard to test.

### FND-CR54-R05 | Major | Governance, operability | CR draft sections 3, 5; task records

The package and the plan it would release do not match.

| Item | Mismatch | Correction |
|---|---|---|
| CR s3.4 | No widened moved set, no third sync barrier, no restore effect | Add them and cite delta 5.1 |
| CR s3.7 and `.114.5` acceptance | "Interruption after every rename returns `Missing`" cannot pass after the last marking item moves `[OBS]` both drafts agree | Use the redline's split criterion |
| `.114.5` description | Points to SA assessment section 3, which lacks the third barrier, the `bak` fix and R01 | Point to the approved delta |
| `.114.4` | No oracle-author split (delta 3.4); no dependency on `.114.2`, although the delta wants the SDD text applied first | Split the task; add the edge |
| `.114.1`, `.114.2` | No `RELEASE_NOTES.md` entry for the applied amendment; project rules require one | Add to `.114.1` |
| Redline against delta 6.6 | V54-01 lacks the stale-scratch exception (OP-W2-3) and the hot-journal allowance; two DAT-8 sentences remain (CR s3.3 and redline 3.2) | Update the redline; present one sentence |
| Delta D-158 and 5.1 | "Entries that do not mark a lost store" is wrong with `chess.db` absent, where `store.id` and sidecars do mark | Say "entries that are not provenance traces (D-137)" |

### FND-CR54-R06 | Major | Data, risk records | CR s4 last row, item A6

**Claim.** Closing `.22.11` and `.22.12` as "not applicable" would leave set-aside power-loss and volume behaviour with no risk record. `.22.11` covers power loss during "intent publication **or provenance movement**". `.22.12` covers "marker, **rename, sync**, or lock behavior" on untested volumes `[OBS]`. D-158 still renames and syncs. The example given as covering the general gap, `.3.71`, is limited to `chess-store` part C `[OBS]`.

**Required action.** In A6, re-scope `.22.11` and `.22.12` to the D-158 rename and sync sequence (or open replacements for Brian's decision, matching RSK-S6). The earlier acceptance covered the CR-45 path; do not carry it over silently. `.22.13` (root lock) and `.22.14` (pre-marker state) can reasonably close if A2 is confirmed, with the concurrency remainder held as RSK-S4.

### FND-CR54-R07 | Minor | Data | U1 and byte preservation; item A3

The redline is right and the SA assessment is not: the DAT-7 base statement does not require keeping the source journal when replay rejects a record, so "already follows" is unsupported `[OBS]`. Neither the CR draft nor A3 says this. State it in A3: if U1 is deferred, no requirement keeps those bytes. Alternative A also needs Brian's reading against RULE-5 and NFR-2 for moves after the rejected record; alternative B leaves a game that can be neither played nor voided, holding its slot. The redline discloses both.

### FND-CR54-R08 | Note | IDs

No collision found `[RAN grep]`. D-154 to D-157 belong to the D4 claim proposal. D-158, D-159, Addendum P (§11.4.24), TBD-37 (TBD-36 is last), UT-DOM-131 and -132, Store note 36, V54-01 to -05 are unused outside these drafts; CR-53 files claim none of them. V54 IDs are correctly marked provisional. `ASM-SCOPE-1`, `TBC-54-A` and `GATE-CR54-DELTA` do not follow the numbered register form; register an `ASM-n` alias when applying. Recheck all numbers at application.

## 3. Reconciliation of redline assumptions A-54-1 to A-54-5

| ID | Assumption | Result against the delta and source |
|---|---|---|
| A-54-1 | No marker, lock, public API, error or stored format | **Holds.** Behaviour still changes: moved set, `SetAside.moved` order, restore on split states (R02); new test failpoint names must be wired under D-143 |
| A-54-2 | `store.id`, then non-provenance, then provenance, with syncs | **Holds with one addition:** a barrier before the first provenance rename. D-158 wording needs R05's fix |
| A-54-3 | Missing-store classification unchanged | **Holds for the delta as written.** Changes if R01 makes `pre-restore` a provenance trace |
| A-54-4 | Retry may use a `-2` archive; `SetAside` names only that one | **Holds.** Backups may then be in the earlier archive; user text must not point only to the latest |
| A-54-5 | Empty readable `chess.db` stays | **Holds** (D-127) |

Redline 3.5 points: the `bak` mismatch is confirmed `[OBS]` and fixed by the widening. The "cannot return `Missing` after every rename" point is correct. Concurrency (U2) stays uncovered.

## 4. Rename-order argument (SA assessment section 3, delta section 5)

| Claim | Verdict |
|---|---|
| Built order moves `store.id` last | Confirmed `[OBS]` `fresh.rs` |
| Database absent: every partial state opens `Missing` today | Confirmed for the listed names `[OBS]` |
| Database empty: only "`store.id` alone" is wrongly accepted | Too narrow, as the delta says: any state after the last provenance entry moves is accepted `[INF]` |
| New order: while a provenance trace remains, open refuses | Holds `[OBS]` `nf4_verdict`, `data_traces`; `[INF]` |
| New order: once none remains, nothing of the old store is left | Holds only after R01. The `bak` fix alone is not enough |
| Two syncs cover reordering under power loss | Insufficient; the delta's third barrier is justified `[INF]`. Power-loss behaviour stays `[UNV]` |
| No new format, lock, API or error | Confirmed |
| "No further `chess-domain` change" | Wrong (finding `.3.12.32`); the CR draft already says so |

Net: the approach is sound and simpler than a marker. Its safety depends on one complete, shared list of trace names. Share the predicates in code, as delta 5.1 requires, and make V54-04 compare every `chess.db*` name the crate writes.

## 5. Other checks

**c-c analysis.** `[OBS]` The added `if cc` block precedes the state and actor checks; `reachable()` allows c-c only in Strict with no pending offer; independent row `A-RD1` gives `state_not_allowed`; no `KNOWN` row. The 120 count and the 144/24/864 option counts are arithmetically consistent. Option B matches D-100 and changes no decision text. `[OBS]` The oracle in `tests/policy.rs` gives `Ok` for a c-c engine offeree in `DrawOffered`, so changing it is required, and the proposed separation of oracle editor, fix author and reviewer is needed to meet the finding's acceptance.

**Gate class.** G2 agreed. No G3 trigger found under SWE-001: nothing is released and no stored format, public command or exit code changes. This depends on A2. D-137's classification becomes one-way at first release, so settle R01 before then.

**Scope beyond the chosen option.** The summary Brian answered did not include the items below.

| Item | Called out in delta | In CR draft or approval items |
|---|---|---|
| c-c code must change, with oracle edits | Yes | Yes (s2, A4) |
| Moved set widened to `chess.db.bak*` | Yes ("not in the CR draft") | **No.** Add to s3 and A4 |
| Third sync barrier | Yes | No (R05) |
| CR-48 FF-3 edit | Yes | Yes (A7) |
| Withdrawal also drops replay-rejection byte preservation and other CR-51 obligations | Redline 2.4 | **No** (R07) |
| `functional_decomp.md`, use-case edits | Redline 5.3 | No; open point OP-54-4 |
| Restore behaviour on split states | **No** | No (R02) |

## 6. Conditions

| # | Condition before package 1 | Owner | Findings |
|---|---|---|---|
| C1 | Resolve `pre-restore` in D-158, V54 cases and A4 | SA, SE | R01 |
| C2 | Disclose and verify the restore and import effect | SA | R02 |
| C3 | Complete the supersession list and Decision Log table | SA or PM, SE | R03 |
| C4 | Fix DAT-8 or its trace, and the term definition | SE | R04 |
| C5 | Align CR draft, redline, delta and the task text changes | PM, SE, SA | R05, R07 |
| C6 | Rewrite A6 | PM | R06 |

R03 item 5 and the task edits in R05 may be listed in the CR as changes applied on approval. A short check of the corrected drafts by this lane is advised.

## 7. Questions Brian must answer

1. **A1:** approve the corrected CR text and local baseline B16?
2. **A2:** is ASM-SCOPE-1 true, including other Macs, copied build trees and custom data directories? Does "distributed" include your own build used for real play on another Mac (TBC-54-A)?
3. **A3 (U1):** resume the replayable prefix, fail closed, or defer to a named owner? If deferred, do you accept that no requirement keeps the journal bytes meanwhile?
4. **A4a (G2):** approve c-c result option B (`state_not_allowed`), and keep-and-correct rather than revert and re-apply?
5. **A4b (G2):** approve the set-aside order, three barriers plus the final sync, and a moved set that includes `chess.db.bak*` and `chess.db.pre-restore-*`? Should `pre-restore` copies also block opening an empty database?
6. **A4c (G2):** accept that after an interrupted set-aside, restore is refused and only a "start fresh" retry works?
7. **DAT-8:** which sentence, and should it also forbid reusing the old store identity? Do you replace your earlier "non-openable until safely resumed" choice (`.3.81.8.3`)?
8. **A5:** replace the `.3.96` corrective path with CR section 6?
9. **A6:** which risk records close, and which are re-scoped to the new rename sequence?
10. **A7:** include the CR-48 FF-3 edit?
11. **A8:** keep the rule that `chess-4wb` waits for `.3.96`, or override it (superseding `chess-a0r.27`)?
12. **A9:** allow a temporary dead-code suppression?

## 8. Limits

Confidence: High on R03, R05, R06; High on R01 and R02 from source reading, neither run; Medium on R04's severity, which is a judgement about requirement strength. Not analyzed: `game.rs` replay beyond the diff, the App code needed for U1, the CR-48 SDD edit, other crates, CR-47 and CR-53, the whole-project ID catalog. This review approves nothing and accepts no risk.

---

## Pass 2: corrections and decision package (2026-12-02)

**Artifact:** CR54-IR-01 version 2.0 (pass 1 above is unchanged). `[Review Board]`, same lane; authored none of the subjects.
**Subjects (sha1, first 8):** design delta v0.2 `67ec7ab4`; redline v0.3 `dcaf6e23`; CR draft iteration 2 `e16ba987`; decision package `66427faa`; task records `.114.1` to `.114.8` as read. CR-53 items were checked only for fidelity to `CR-53-se-positions.md` and `CR-53-independent-review.md` pass 2.
**Method:** reading only. No build or test. No tracker write, gate action or risk disposition.

### P2.1 Verdict

**CR-54 corrections: C1 to C6 met.** **Decision package: READY WITH CONDITIONS. It should not go to Brian as written.** Apply P01 to P06 (Major) and P07 to P14 (Minor). They are text and task-record edits; applied as worded, no further review round is needed. No second REWORK is declared.

### P2.2 Conditions

| Condition | Status | Basis and residue |
|---|---|---|
| C1 `pre-restore` | **Met** | Delta 5.1 moves every `chess.db*` root entry but `chess.db`; provenance addition; real-restore fixture (delta 10 item 7, V54-01); A4b is package item 6 |
| C2 restore and import | **Met** in delta 5.3, 6.5, 10 and redline 3.7, V54-06 | Package item 7 understates it (P08) |
| C3 supersessions | **Met** | CR s4 and s5, redline 5.1 and 6, delta 6.1 and 6.4. Package does not name what is superseded (P07) |
| C4 DAT-8 | **Met** | Clauses (a), (b), testable term, `.3.81.8` basis (redline 3.2 to 3.4) |
| C5 alignment | **Met with residue** | One sentence; split criterion; tasks `.114.1`, `.4`, `.5`, `.8` correct. Residue: P04, P05; delta 10 item 6 still says "non-marking" (read "not a provenance trace"); delta 6.4 puts "Meets DAT-8" into Store note 36 (write "Designed to meet DAT-8; not verified"); redline 5.3 says four cases (five or six apply), has two sections numbered 8, and section 8 self-check still names 0.2 |
| C6 risk records | **Met** | CR A6 and package item 10 |

### P2.3 Package corrections

| ID | Severity | Wrong or misleading | Exact correction |
|---|---|---|---|
| P01 | Major | "Accept all" would pass the CR-53 G2 items 12 to 15, and item 9, although only two lines are excluded | Change "Two lines need your own words" to "These lines need your own words". Add: `I pass G2 for the CR-53 contract, items 12 to 15, as recommended: yes / no` and `I pass G2 for the CR-48 architecture wording, item 9: yes / no`. State that "accept all" passes no gate |
| P02 | Major | No item asks Brian to approve the main GATE-115 change: replay rejects a saved computer-vs-computer draw offer (D-159, delta 6.2, 6.3) | Append to item 5: "Under every option except D the replay change already in the code is kept: a saved computer-vs-computer draw offer is rejected on replay with the existing `WrongState` error, with no handling for older journals. That game cannot be resumed until item 3 is built. Your G2 line approves this too." Under D it is re-applied |
| P03 | Major | CR-53 omits that an unconfirmed save can leave the game marked although no analysis ran, and the SE's DAT-7 reading that approval would rest on | Add to "You are told": "An unconfirmed save can leave the game marked as having used analysis although none ran. Approving item 13 also reads DAT-7's all-or-nothing list as not covering analysis. Repeated attempts during a stall could make moves fail with a full queue." |
| P04 | Major | "Without the G2 line, only documents change" implies the design documents may record D-158, D-159 and the domain SDD change without G2. `.114.2` depends only on `chess-cn6` | Replace with: "Without the G2 line, only the requirement, trace and Decision Log edits are applied (`.114.1`). The architecture, SDD and GATE-115 edits and all code wait for G2." Add a dependency of `.114.2` on `chess-ama`; change CR s5 "After" for `.114.2` to match; add in CR s8 that A1 without A4 does not apply D-158 or D-159 |
| P05 | Major | Time is understated. CR s5 path is 60 + 210 + 90 + 60 = **420 min (7 h)**, not 360 | Package: "about 21:00 at the earliest (estimate: 7 hours of work, slow tests)". CR s5: "about 420 min (7 h)" |
| P06 | Major | Replacing Brian's own earlier choice (`.3.81.8.3`) is folded into item 2. The redline requires him to say it, and its Decision Log row needs his words | Add a line: `I replace my earlier choice that an interrupted "start fresh" stays unopenable until resumed: yes / no`. Add: "If no, CR-54 and the new DAT-8 need rework." |
| P07 | Minor | Item 2 does not name the other decisions replaced; "Reject: the old marker design resumes" overstates | Add to item 2: "It also replaces CR-46 Option A (reading older journals), your older-version launch rule and forward-only limit for the marker, your GATE-115 Option B answers, and the remaining scope of CR-49 to CR-52 (full list: CR-54 section 4)." Replace the Reject text: "Reject: the earlier marker and legacy-journal path stays in force; its designs are unapproved or returned for rework (estimate 22 to 25 hours before further rework)." |
| P08 | Minor | Item 7 omits a lost function and that import is not yet possible on a half-moved folder | Replace the Accept text: "Accept: after the retry, you can import from a backup or export in any `missing-<date>` folder (recovery screens are not built yet). Moves recorded only in the moved journals are replayed by no command; their files are kept." |
| P09 | Minor | Item 6 omits hand-made files; "stays broken for any store that was ever restored" is broader than the evidence | Add "and any hand-made file whose name starts `chess.db`". Replace the Reject text: "Reject the design: as read in the code (not run), 'start fresh' cannot finish for a store that was restored and later loses its database file, and the new DAT-8 identity clause is not met." |
| P10 | Minor | Item 3 omits the requirement reading each ruling needs | A, add: "You also accept that DAT-7 governs this case although RULE-5 and NFR-2 promise acknowledged moves; if nothing before the record is readable, the game is offered for voiding." B, add: "RULE-5 and NFR-2 are not met for that game; say whether that is a stated exception." |
| P11 | Minor | Item 9: the architecture wording is G2 (delta section 9) but unlabelled; closing finding `i82.6` is bundled into it, while the authority note says no finding is closed | Label item 9 "(G2)". Move the closure to its own sentence: "Separately: may I close process finding `i82.6` on its recorded evidence? yes / no". Change "closing any finding" to "closing any other finding" |
| P12 | Minor | Item 8 override passes a G2 gate without his words or its conditions | Add: "Override requires your own words: 'I pass `chess-4wb` with conditions'. Conditions: `.3.12.6` stays blocked until worker review and the CR-43 Store implementation and review; the code must match the approved SDD." |
| P13 | Minor | CR-53 fidelity | Group 4 opening: "Review verdict: ready with conditions for items 12 and 13; not ready for a deadline as first written, for merge, or to close `chess-19w.7`. Its conditions on the owning-task wording (in item 16) and three corrections (CR53R-10 to 12) are not yet met." Item 12: "stored public contract change" to "public contract change". Item 14: "may need changes to architecture section 5.1 and the app design; the architect and protocol owner have not confirmed. Waiting leaves under about 8 s (3 s with engine start), about 6 s (1 s) if the search runs to its kill point; under 5 s a busy database shows as 'unconfirmed'." Item 15: add "If both waits run in full the result is 'unconfirmed'; under 3 s remain for other work and the screen. You may name another value above 5 s and below 10 s." Replace "the architect disagrees" with "the architect's design recommended measuring first". Item 16: add "needs the B16 baseline of item 2" and "authorizes no merge" |
| P14 | Minor | Closing text is out of date or incomplete | "One-way items": add item 5 (loosening or removing the replay rejection becomes a compatibility decision). "Not re-checked": replace the first two bullets with "CR-54 delta v0.2, redline v0.3, CR draft iteration 2 and the task records were re-checked by reading (review pass 2); nothing was run." Group 1 authority: add "The G2 line counts only if item 1 is yes and items 2 and 4 are approved. The superseded tasks are closed and both gate texts rewritten before G2 is recorded." |

### P2.4 Found accurate

Items 1, 4, 5 option table, 10 and 11; the statement that nothing proposed has been built or run; the scope note in Group 1 apart from the points above; the authority lines on commit, push, merge, corrective acceptance and risk acceptance. The package claims no approval; P01, P04, P11 and P12 are the places where an answer could be read as more than Brian said.

### P2.5 Limits

Not analyzed: CR-53 design merits beyond fidelity, the CR-44 SDD amendment, CR-48 evidence for `i82.6`, estimates other than the sums above, any behaviour by execution.
