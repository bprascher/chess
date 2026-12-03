# Scope assessment: legacy and older-binary protection in GATE-115 and CR-45

**Date:** 2026-12-02 · **Author:** system-architect (assessment only) · **Input:** commit b01458c, branch `wip/phase3-checkpoint-2026-12-02`
No code, controlled document, tracker record or gate was changed. No risk is accepted and no gate is passed.
Evidence tags: `[OBS]` read, `[RAN]` executed, `[INF]` inferred, `[UNV]` unverified. All effort figures are `ESTIMATE`.
Mode: Review. Estimated gate for the proposed change request (CR): blast 2, reversibility 1, novelty 0, regulatory 0, cost 1, data 2, coupling 2 = 8, R1. Project design gates (G1 to G3) are separate.

## 1. Premise check: confirmed within the limits shown

| Check | Result |
|---|---|
| Git tags, local and `origin`; GitHub releases | None listed `[RAN]` |
| `chess` CLI and desktop `main` | `fn main() {}`; `chess-server` library is empty `[OBS]` |
| `ui/` | `package.json`, lock file and `tsconfig.json` only `[OBS]` |
| App bundle or installed command | No `.app`/`.dmg` found under `target/` (depth 4), nothing in `/Applications`, no `chess` on `PATH` `[RAN]`. `target/debug/chess` and `chess-desktop` are builds of the empty mains `[INF]` |
| Default data directory `~/Library/Application Support/Chess` | Does not exist on this Mac `[RAN]` |
| Could any code version write a computer-vs-computer (c-c) draw offer? | Not by command: `offer_draw` denies c-c (`policy.rs:470-473`) and `Game::decide(OfferDraw)` checks it; the GATE-115 diff did not change either `[OBS]`. Only a defect, a hand-built journal or tampering could |

Limits: other Macs, copies of the build tree and custom `--data-dir` locations were not checked. Libraries can write stores from tests or custom code. Brian's statement covers these.

**Proposed assumption ASM-SCOPE-1:** no build able to write user data has been distributed, and no existing store or journal must be kept readable. **Expires** at the first distributed build that can write a store. From then on, stored-format rules are one-way. NFR-2 crash safety for the current version is not relaxed by this assumption.

## 2. Classification

N = needed regardless · L = only for pre-existing data or older binaries (or only for the mechanism built to protect them) · U = unclear.

### 2.1 Requirements and design elements

| Item | Class | Note |
|---|---|---|
| NFR-2, RULE-5, DAT-5, original DAT-7, D-66, D-83, D-126, D-127, D-137 | N | Bind now. Not touched |
| Architecture §4.4: no c-c draw offers, enforced at policy and replay | N | Finding .3.12.27 |
| Existing GATE-115 code (policy denies c-c `RespondDraw`; replay rejects c-c `DrawOffer`) | N | Strict replay is only a compatibility problem if legacy journals exist |
| CR-46 Option A: legacy-tolerant replay, `DrawDropped` recovery of a legacy offer | L | |
| GATE-115 recovery intent, candidate/archive protocol, version fence or schema bump (G3) | L | |
| CR-51 DAT-7 draft: validate before first projection | U, mainly L | Written for legacy suffixes. The mechanism also covers any invalid record caused by a defect (U1) |
| CR-51 DAT-7 draft: Store-ahead selection and provenance (TBR-51-01) | L | Exists because an older binary may have applied the suffix |
| CR-51 DAT-7 draft: preserve source bytes; report recovered count; actionable failure | N | Already follows from NFR-2, DAT-7, NFR-9 |
| CR-51 whole-store quarantine, backup barrier, inspection lease | L | |
| DAT-8 intent: an interrupted set-aside is not a successful first launch | N | A first-version case. Brian chose to require it |
| DAT-8 wording "marker-aware"; CR-45 marker, root-wide lock, guard handoff, capability changes to public helpers | L (mechanism) | Not needed to meet the intent (section 3) |
| L1 forward-only scope; D1 older-binary launch floor; pre-marker risk .22.14 | L | No pre-existing stores or older binaries |

### 2.2 Open findings

| Finding | Class | Disposition under Option A (proposed) |
|---|---|---|
| .3.96 Critical, code before G2 | N | Process finding; unaffected by data premise. Needs Brian's corrective path |
| .3.12.27 c-c draw policy/replay | N | Met by existing code once accepted |
| F-115-R2-01; FND-CR51-R01..R05; FND-CR51-APP-01/02 | L | Moot with the recovery protocol withdrawn, except U1 |
| FND-CR51-R06 | U | Count and front-end message belong to later front-end design; mixed-damage protocol part is L |
| FND-CR52-IR01, IR02, IR05, IR06; FND-CR52-01..04; FND-CR49-R01/R04; SE-CR49-01 | L | Moot without a marker |
| FND-CR52-IR03, IR04 | L, with a U remainder | Marker mapping is moot. General recovery messages (NFR-9) and restore versus set-aside concurrency stay (U2) |
| .3.81.8 FIND-CR43-REV-03 | N | Fix by rename order |
| .3.81.6, .3.81.7 (WAL probe, live journal lock) | N | Code appears to address both (`fresh.rs` private copy, `lock_journals`) `[OBS]`; still need re-review |

### 2.3 Unclear items that remain real

- **U1. A replay-rejected record in a CRC-valid journal.** `resume.rs` returns `ResumeAppError::Replay` and recovers nothing; the Store has already applied the journal `[OBS]`. App SDD UT-APP-30 expects `JournalUnreadable` for an illegal move `[OBS]`. This gap exists with or without legacy data. Needs a ruling: does DAT-7 "cannot be read in full" include replay rejection? If yes, resume from the replayable prefix (may need a Store rebase `[UNV]`). If no, fail closed, keep the bytes, record it in DAT-7. SA recommends yes, handled as ordinary App A work, not on the CR-51 protocol. Confidence Low until the Store path is inspected.
- **U2. Two processes in recovery mode** (restore and set-aside at once). No requirement names it; no front end exists. Log as a risk and revisit when recovery commands are built `[UNV]` for actual harm.

## 3. Set-aside needs no marker

From source `[OBS]`, behaviour `[INF]`, not run:

- `prepare_fresh` moves entries in path order with `store.id` forced **last**.
- With `chess.db` absent, `has_traces_of_a_store` counts `store.id`, so every partial state already opens as `Missing`.
- With an empty `chess.db` kept (D-127), `store.id` is not a trace (D-137). The only partial state accepted as first launch is: everything else already moved, `store.id` left. No journal or backup is lost, but the new store reuses the old identity.
- **Change:** move `store.id` **first**, then entries that are not provenance traces (temp `store.id` files, SQLite sidecars, empty folders), then provenance traces. While any provenance trace remains, `Store::open` returns `Missing`. When none remains, the set-aside is complete in substance and a new identity is written.
- Add a directory sync after reserving the archive and after moving `store.id`. If a power loss reorders renames, any unmoved trace still blocks first launch `[INF]`. This is not power-loss evidence.
- No new file format, lock, public API or error.

Costs: a retry puts the remainder in a second `missing-<date>-2` folder (all bytes kept; the returned `SetAside` names only the second). This differs from the CR-45 v1.2 "resume the same archive" design property, which no requirement states.

## 4. Options

| | A. Remove legacy scope; reorder renames; keep GATE-115 code (recommended) | B. Remove legacy scope; keep a forward-only marker | C. Revert and accept as is |
|---|---|---|---|
| GATE-115 | Keep strict code; present for G2 and corrective acceptance | Same as A | Revert the four-file c-c change (about 77 lines); .3.12.27 stays open for a later approved plan |
| Set-aside | Section 3 | Marker and root lock without D1/L1 | No code change; Brian dispositions .3.81.8 as no data loss and amends or withdraws DAT-8 |
| Gate | CR; G2 (Brian). No G3 trigger: no stored format, public command or exit code `[INF]` | CR; G2 and G3 (new on-disk marker) | CR; G2 for the finding and requirement disposition |
| Effort | about 7 h, 9 h with 25% contingency | about 15 to 20 h, low confidence | about 3 h now; c-c fix returns later (about 3 h) |
| Main weakness | Split archive on retry; U2 not locked out | IR01 to IR04 still need solving | Leaves a known policy defect and reused store identity |
| Confidence | Medium-high for GATE-115; Medium for reorder until tests run | Low | Medium |

For comparison, planned work left on the current path is about 22 to 25 h (`.21.5`-`.21.7` 630 min, `.22.3`-`.22.5` 540 min, readiness and reviews about 300 min), before further rework or the G3 protocols. Treat it as a floor.

**Recommendation: A.** It meets every requirement found to bind now, removes both one-way stored-state designs, and replaces them with a reversible ordering change.

**Revert variant (A-r):** revert the unaccepted code, approve the CR, then re-apply it. .3.96 itself names revert as a corrective path `[OBS]`. It gives a cleaner sequence for about 2 h more and the same end code. Not recommended, but a sound choice if Brian prefers that no unapproved code is ever adopted. Neither path erases the history or permits retroactive approval.

## 5. Minimum CR content for Option A

1. **Decision:** record ASM-SCOPE-1 and its expiry in the requirements Decision Log.
2. **DAT-7:** withdraw the four CR-51 draft bullets (mark withdrawn, keep history). Record the U1 ruling, or an open item with an owner.
3. **DAT-8** (same ID) restated, for example: "While a Store set-aside is incomplete, so that data of the earlier store that marks it as lost is still in the data directory, the Game shall not report the directory as a successfully initialized first-launch store." Remove marker scope and L1.
4. **Architecture/SDD:** amend D-119 order (addendum section on `create_fresh`, item 7) and Store SDD note 14; supersede Store SDD note 35, the CR-51 Store and App sections, and the CR-49 and CR-51 traces. Check notes 22, 29, 33 for consistency.
5. **GATE-115 record:** dated addendum: compatibility answer is "none required"; legacy c-c offers are rejected at replay with the existing `WrongState`; no migration. The process-sequence disclosure and the SA G1 refusal stay.
6. **Code:** set-aside order and syncs in `chess-store` only. No further `chess-domain` change.
7. **Verification:** interrupt after every rename (fault injection and process kill), for absent and empty `chess.db`: `Store::open` returns `Missing` and creates no store data; retry completes; byte and path manifest shows nothing lost; new `store.id` differs. Rerun the GATE-115 tests and the full offline gate. Power loss is not tested.
8. **Independent review** of the document change and of the code, including re-check of .3.81.6/.7. SA or PM decides whether review .3.12.29 still covers the GATE-115 code at b01458c.
9. **Tracker:** re-scope or close as superseded: `.21.5`-`.21.7`, `.22.3`-`.22.5`, `.3.101.5`, `.3.106.*`, `.3.107.*`, gates `chess-45r`, `chess-kn0`. Keep `chess-ama` (G2) and `chess-26s` (corrective acceptance), re-pointed to the new evidence. Re-baseline.

### Decisions of Brian's this would supersede

| Decision | Effect |
|---|---|
| `chess-a0r.21.8`: CR-46 Option A (B11) | Legacy-tolerant replay and app recovery direction withdrawn |
| GATE-115 Option B (compatibility design first, `chess-ama` comment) and choice 2 (`.21.9`); Option B again (`.3.102`) | Compatibility question answered by the premise |
| CR-50 (`chess-y84`) and CR-51 (`.3.110`) | Remaining scope cancelled; artifacts kept as history |
| CR-45 approval (B12) and CR-49 (B13) | Goal and DAT-8 intent kept; marker candidate and its alignment withdrawn |
| `.22.7` L1, `.22.8` D1, `.22.9` v1.2 boundary | Withdrawn or moot |
| CR-52 scope (`chess-kqz`) | Remaining scope cancelled |
| D-119 (2026-11-11), rename order only | Amended: `store.id` first |
| `.22.10`-`.22.13` accepted evidence-gap risks; `.22.14` open risk | Marker-specific items become not applicable; Brian closes them. General NFR-2 power-loss and volume gaps recorded elsewhere stay |

### What is removed and what remains

- **Removed:** recovery intent, version fence, legacy replay mode, quarantine and backup barrier, Store-ahead provenance oracle, set-aside marker, root-wide lock and guard handoff, launch floor, pre-marker policy.
- **Remains:** GATE-115 G2 and corrective acceptance; .3.96; set-aside fix and its tests; .3.81.6/.7 re-review; U1; U2 as a risk; App A work blocked on CR-45 (`.3.12.14`) now waits on the smaller fix; other CRs (CR-47, CR-48, CR-53) were not assessed.

### Effect on the unaccepted GATE-115 code

Unchanged and still unaccepted until Brian passes G2. The CR is the "explicit CR and new baseline with a defined legacy-journal behavior" path that .3.96 asks for; independent review, focused verification and Brian's acceptance are still required. Until U1 is built, a journal holding such a record cannot be resumed: bytes are not appended to by the failing path `[OBS]`, but the user would get no recovery.

### Re-estimate, Option A

| Task | Owner | Minutes |
|---|---|---|
| CR, requirement and Decision Log edits | SE | 60 |
| Architecture, SDD and gate-record edits | SA | 90 |
| Independent document review | fresh SA | 45 |
| Set-aside reorder and interruption tests | SWE | 90 |
| Independent code review (with .3.81.6/.7) | fresh SWE | 75 |
| Trace and corrective evidence | SE | 60 |
| **Total** (25% contingency gives about 525) | | **420** |

U1 is not included (about 2 to 4 h, low confidence).

## 6. Residual risks (none accepted)

| ID | Risk | Handling |
|---|---|---|
| RSK-S1 | If the premise is wrong and a legacy store exists, it gets no special recovery | Brian confirms ASM-SCOPE-1 |
| RSK-S2 | If compatibility is forgotten at first release, a later change could strand user journals | Add the ASM expiry to release gate checks |
| RSK-S3 | If the rename order or trace list changes later, the gap can reopen | Fitness check: the every-rename interruption test |
| RSK-S4 | Concurrent recovery commands (U2) | Revisit at front-end recovery design |
| RSK-S5 | Replay-invalid journal gives no recovery until U1 is done | Rule on U1 before App A acceptance |
| RSK-S6 | Power-loss and volume behaviour of renames and syncs unverified | Do not claim it |

## 7. CR-51 pass-2 review (.3.106.3) and CR-52 v0.2 work (.3.107.1)

**Under Option A, neither is worth finishing.** Both examine designs the CR withdraws, and pass 2 cannot resolve the Store-ahead question that only legacy data raises. Both leases had expired when read `[RAN]`. Suggest the PM hold further dispatch (including follow-on CR-52 reviews) now, and close them as superseded only after Brian approves the CR. If Brian chooses B, .3.107.1 and its verification are still needed in reduced form; .3.106.3 is not, once legacy scope is dropped. If Brian rejects the premise, resume both. The one question worth carrying over is U1.

## 8. Self-check and limits

Not an independent review. Not analyzed: CR-47/48/53; all public callers; restore internals; front-end design; the Store path needed for U1; whether every tracker item listed is complete. No tests or builds were run. The reorder argument in section 3 is from source reading and must be proved by the tests in section 5.

**Needs Brian:** confirm ASM-SCOPE-1; choose A, A-r, B or C; rule on U1 (or defer it with an owner); then the G2 and corrective gates in the normal order.
