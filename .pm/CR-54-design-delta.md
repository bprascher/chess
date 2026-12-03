# CR-54 design delta (proposed text) and finding `chess-a0r.3.12.32`

| Field | Value |
|---|---|
| Artifact ID / version | CR54-SA-DELTA-01 / 0.2 (one correction round after review CR54-IR-01; v0.1 sha1 `f11b7bb1`) |
| Date | 2026-12-02 |
| Owner / stance | System Architect / Engineer (`[Architect]`). Not an independent review (that is W3) |
| Status | **DRAFT. Nothing here is approved, applied or binding.** Brian Prascher chose only the option ("Go with option A", relayed, `chess-a0r.3.113`). No code, test or controlled document was changed |
| Inputs | CR-54 draft; SA scope assessment sections 3 to 5; `CR-54-requirement-redline.md` v0.1; `docs/architecture.md`; Store, App and Domain SDDs; GATE-115; `chess-domain` policy code and tests; `chess-store` `fresh.rs`, `datadir.rs`, `open.rs`; CR-48 decision and SA review. v0.2 adds `CR-54-independent-review.md` and `chess-store` `restore.rs`, `rowio.rs`, `store/part_c.rs` |
| Source state | Branch `wip/phase3-checkpoint-2026-12-02`, `b01458c`. `README.md`, `RELEASE_NOTES.md`, `docs/requirements.md` had uncommitted edits from other work during preparation. Anchor edits by ID and quoted text |
| Tags | `[OBS]` read, `[RAN]` executed, `[INF]` inferred, `[UNV]` unverified |
| Gate estimate | `GATE-CR54-DELTA`: blast 2, reversibility 1, novelty 0, regulatory 0, cost 1, data 2, coupling 2 = 8 (R1) `[INF]`. Project gate **G2** (section 9) |

## 1. Recommendation

1. **Finding `.3.12.32`: keep the c-c work and correct it (option B).** In c-c, `RespondDraw` returns `state_not_allowed` in every unfinished state. Change one condition in `policy.rs`, one condition in the oracle in `tests/policy.rs`, and the new focused test. The independent table does not change. Confidence **High** on the diagnosis, **High** on fit with D-100.
2. **Set-aside:** adopt the reorder (`store.id` first, then entries that are not provenance traces, then provenance traces) with **three** sync barriers plus the final one. Move **every root entry whose name starts with `chess.db`, except `chess.db` itself**, and add `chess.db.pre-restore-*` to the D-137 provenance traces. Neither is in the CR draft v1; both need approval. After an interrupted set-aside, restore is refused until "start fresh" is retried (section 5.3). Confidence **Medium** until the interruption tests run.
3. The SA assessment's rename-order argument reaches the right design but states the current gap too narrowly and misses the `bak` mismatch (section 5).

## 1a. Dispositions of review findings (author's proposals; closure is the reviewer's or Brian's)

| Finding | Disposition in this delta | Where | Left for |
|---|---|---|---|
| R01 pre-restore copies | **Accepted, fixed in the design.** One rule: move every `chess.db*` root entry but `chess.db`. `chess.db.pre-restore-*` becomes a provenance trace (amends D-137). Real-restore fixture added | 5.1, 6.1, 6.4, 10 | Brian (A4); SE: redline A-54-3 and V54 cases |
| R02 restore after interruption | **Accepted as a cost, disclosed and to be verified.** No code to keep restore working on a split directory | 5.3, 6.5, 10 | Brian (accept at `chess-ama`); SE: NFR-9 wording |
| R03 supersessions | **Design items done:** D-158 names D-119 items 5 and 7, D-136 and `.3.81.8.3`; Store SDD layout row and D-119 note added | 6.1, 6.4 | PM: CR list, A8, gate texts and superseded tasks; SE: Decision Log rows |
| R04 DAT-8 strength | **Design supplies the properties** P1 to P3 and the term definition. SE owns the requirement sentence | 5.4, 6.6 | SE |
| R05 consistency | **Delta side done:** D-158 wording; App text no longer names only the latest archive; task changes listed | 6.1, 6.5, 11.1 | PM: CR s3.4, s3.7, tasks; SE: redline |
| R06 power loss and volumes | **Agreed.** The D-158 sequence has no evidence and no inherited acceptance | 5.5 | PM: rewrite A6; Brian dispositions |
| R07 bytes under U1 | **Agreed.** The SA assessment's "already follows" is withdrawn for replay rejection | 4 item 5, 11 | PM: A3 text; Brian |
| R08 IDs | No change; D-158, D-159, UT-DOM-131, -132 rechecked at application | 6 | SE: `ASM-n` alias |

## 2. Test run and analysis of both failing tests

### 2.1 Run

`[RAN 2026-12-02]` `cargo test -p chess-domain --test policy --test policy_independent --offline --no-fail-fast` at `b01458c` (`--no-fail-fast` added so both targets run; no `RUSTFLAGS` set). Exit 101.

| Target | Result | First failure |
|---|---|---|
| `policy` | 21 passed, 1 failed | `ut_dom_020_ply_5_full_product_equals_the_table_oracle`, `tests/policy.rs:266`: `RespondDraw{White, Human}`, Training, c-c, `AwaitingMove`: left `Err(DrawNotAvailable)`, right `Err(StateNotAllowed)` |
| `policy_independent` | 4 passed, 1 failed | `df_08_policy_check_agrees_with_the_independent_table_except_the_known_findings`, `:379`: "120 unexplained differences"; the five printed are row `A-RD1`, Strict c-c `AwaitingMove`: table `state_not_allowed`, implementation `draw_not_available` |

`[RAN by the coordinator, filtered output read by this author]` A full `cargo test -p chess-domain --locked --no-fail-fast` the same day reported exactly these 2 failing targets.

### 2.2 Cause

`[OBS]` `crates/chess-domain/src/policy.rs`, `Action::RespondDraw` arm: the added `if cc { return deny(DeniedReason::DrawNotAvailable); }` runs before the state, offeree and actor checks. It is the only production change in `policy.rs` against `main` `[RAN git diff main..b01458c]`. The global `voided` and `game_over` rows run before it.

### 2.3 All 120 differences (`df_08`)

| Step | Evidence |
|---|---|
| Reachable c-c contexts: Strict only, no pending offer, so no `DrawOffered`; 9 states x 2 turns x 3 `offer_blocked_for` = 54 | `[OBS]` `reachable()` and `cases()` |
| Of these, 5 states reach the arm (`AwaitingMove`, `EngineThinking`, `EngineError`, `Paused`, `Suspended`): 30 contexts x 4 (`by`, `actor`) = **120 cases** | `[INF]` arithmetic |
| Each of the 120 differs: code gives `draw_not_available`, row `A-RD1` (`state=!DO`) gives `state_not_allowed` | `[OBS]` |
| The run reports exactly 120 unexplained differences, and the table has no `KNOWN` row | `[RAN]`, `[OBS]` |
| Therefore the 120 cases above are the whole set; there is no second cause | `[INF]` from the three rows above |

### 2.4 All differences against the `tests/policy.rs` oracle

The test stops at its first mismatch, so the run shows one. A scratch Python transcription of the two oracles and the three candidate rules, not the Rust code, counted the full product (both modes, all states, all pending-offer values; 1,440 c-c `RespondDraw` cases) `[RAN on the model; INF for the Rust test]`:

| Mismatch at `b01458c` | Cases |
|---|---|
| Oracle `state_not_allowed`, code `draw_not_available` (all six unfinished states, `DrawOffered` included) | 840 |
| Oracle `ok`, code `draw_not_available` (synthetic c-c `DrawOffered`, engine offeree) | 24 |
| **Total** | **864** |

The same model reproduces the 120 for the reachable set.

### 2.5 Why the evidence missed it

`[OBS]` The GATE-115 evidence table lists filtered test names only. Acceptance for every code task here should be the full crate test run.

## 3. Expected c-c `RespondDraw` result

### 3.1 Constraints

| Source | Text or fact |
|---|---|
| Architecture §4.4 row "Offer draw" | c-c: not allowed `[OBS]` |
| D-100 (Brian, 2026-11-09, relayed) | `RespondDraw` by the offerer or a mismatched actor is `state_not_allowed`; "The five `draw_*` reasons name offer problems only and stay as they are" `[OBS]` |
| Domain SDD 3.11.5 `RespondDraw` row and note (d2) | Only reason listed is `state_not_allowed`; "the `draw_*` reasons name offers only" `[OBS]` |
| Architecture §4.4 "Draw offer" bullet | Lists `draw_not_available` (c-c) among reasons for rejected **offers** `[INF reading]` |
| `Game::decide(RespondDraw)` | Returns `state_not_allowed` when no offer is pending, before calling `Policy`. In c-c no command or accepted replay can set a pending offer, so the `Game` path already answers `state_not_allowed` `[OBS game.rs]`, `[INF]` |

### 3.2 Options

All four `(by, actor)` combinations give the same result in every cell.

| c-c state | `main` | `b01458c` (option C keeps it) | A: state first, then c-c | **B: uniform (recommended)** |
|---|---|---|---|---|
| `AwaitingMove`, `EngineThinking`, `EngineError`, `Paused`, `Suspended` | `state_not_allowed` | `draw_not_available` | `state_not_allowed` | **`state_not_allowed`** |
| `DrawOffered` (synthetic: unreachable), offeree with `actor = Engine` | allowed | `draw_not_available` | `draw_not_available` | **`state_not_allowed`** |
| `DrawOffered`, any other `by` or `actor`, or no pending offer | `state_not_allowed` | `draw_not_available` | `draw_not_available` | **`state_not_allowed`** |
| `Completed`, `Finalized`, `Aborted` | `game_over` | `game_over` | `game_over` | **`game_over`** |
| `Voided` | `voided` | `voided` | `voided` | **`voided`** |
| `allowed_actions` lists `RespondDraw` | only synthetic `DrawOffered` | never | never | **never** |

h-h and h-c results do not change under A, B or C.

| | A | **B** | C: keep code, change both oracles | D: A-r, revert, then re-apply B after G2 |
|---|---|---|---|---|
| Changed policy cases against `main` (full product, model) | 144 | **24** | 864 | 0 until re-applied, then 24 |
| D-100 and SDD "draw_* name offers only" | Strains it in synthetic `DrawOffered`, including D-100's wrong-actor cases | **Consistent; no decision text changes** | Contradicts it; needs Brian to amend D-100 | Consistent after re-apply |
| Code | reorder branch | **one condition** | none | revert 4 files, later re-apply |
| `tests/policy.rs` oracle | change | **one condition** | change | unchanged, then change |
| Independent table | unchanged | **unchanged** | change a baselined reading | unchanged |
| New focused test | extend | **change expected reason, extend** | extend | removed, then restored |
| Main weakness | Two reasons for one impossible action | A caller cannot tell "c-c" from "wrong state"; no caller needs to `[INF, scoped search]` | Largest semantic change, for a test's sake | `.3.12.27` open again; `ut_app_05` would fail against the reverted policy `[INF]`; about 2 h more (SA ESTIMATE) |

**Recommendation: B.** Revisit if a front-end must explain to a c-c watcher why a draw reply is refused; that would be a new reason (protocol, G2).

### 3.3 Code and oracle change for B (not applied)

Production, `policy.rs`, `RespondDraw` arm: delete the three-line `if cc` block and replace the final condition:

```rust
allow_if(
    !cc && state == GameState::DrawOffered && offeree && actor_ok,
    not_allowed,
)
```

Oracle, `tests/policy.rs`, `RespondDraw` arm: `if st == S::DrawOffered && ...` becomes `if !cc && st == S::DrawOffered && offeree_ok && actor_ok`.

Focused test `cc_cannot_respond_to_draw_but_hh_and_hc_responses_remain_available`: expect `StateNotAllowed`; cover every unfinished c-c state, both `by`, both actors, and `allowed_actions`.

`tests/data/policy_independent_table.txt`: **no change**. `A-RD1` already gives the reachable answer, and synthetic c-c `DrawOffered` is excluded as unreachable `[OBS]`. A new c-c row would add nothing.

### 3.4 Who may change the oracle

The finding's acceptance reads: "any oracle change is made or checked by someone other than the fix author" `[OBS]`. Proposed order:

1. Brian approves the result table at G2 (`chess-ama`); the domain SDD text (section 6.3) is applied first.
2. A software-engineer invocation that is **not** the `.114.4` fix author edits the `tests/policy.rs` oracle and the focused test from the SDD text alone.
3. The `.114.4` author edits `policy.rs` only.
4. The fresh reviewer (`.114.6`), a third invocation, checks both and confirms the independent table is byte-identical to `b01458c`.

The PM needs to split `.114.4` or add a task; its description does not separate the two roles.

## 4. GATE-115 addendum (new section at the end of the record)

> ## Addendum (CR-54, `<approval date>`)
>
> Nothing above is rewritten. The process sequence disclosure and the System Architect's refusal of G1 stand.
>
> 1. **Compatibility.** Under ASM-SCOPE-1 (requirements; expires at the first distributed build that can write a store) no existing journal must be kept readable. No legacy replay mode, migration, quarantine or recovery protocol is required.
> 2. **Replay.** A c-c `Fact::DrawOffer` is rejected with the existing `ReplayError::WrongState { state }`. Replay keeps the valid prefix.
> 3. **Policy (replaces the c-c `RespondDraw` result in "Change proposal" and "Q2").** c-c `RespondDraw` returns `state_not_allowed` in every unfinished state; `voided` and `game_over` still take precedence. Against `main`, only a supplied synthetic c-c `DrawOffered` context with an engine offeree changes, from allowed to `state_not_allowed`.
> 4. **Defect found after this record's evidence.** The code at `b01458c` returned `draw_not_available` and failed `ut_dom_020_...` and `df_08_policy_check_...` (120 reachable cases). The evidence above and review `chess-a0r.3.12.29` ran filtered tests (finding `chess-a0r.3.12.32`).
> 5. **Recovery limit.** Until the DAT-7 question on replay-rejected records (U1) is ruled and built, such a journal cannot be resumed. While U1 is deferred, no requirement says its bytes are kept.
> 6. **Gate.** G2 at `chess-ama`; corrective acceptance at `chess-26s`. No approval is backdated.

If U1 is ruled at approval time, item 5 names the ruling.

## 5. Rename-order argument checked against source

| SA assessment section 3 claim | Check | Result |
|---|---|---|
| `prepare_fresh` moves in path order with `store.id` last | `[OBS]` `fresh.rs`: sort key `(is store.id, path)` | Confirmed. The built order is temp `store.id`, `backups`, `chess.db*`, `journal`, `store.id`; D-119 item 7 and Store SDD wording differ from it |
| With `chess.db` absent every partial state opens as `Missing` (current order) | `[OBS]` `open.rs` checks `has_traces_of_a_store` first; it counts `store.id` | Confirmed |
| With an empty `chess.db`, the only partial state accepted as first launch is "only `store.id` left" | `[OBS]` + `[INF]`: the open refuses only for provenance traces (or zero-length db with non-empty `-wal`) | **Too narrow.** Any state after the last provenance entry moved is accepted. Example: provenance only in `backups/`; after it moves, SQLite sidecars, an empty `journal/` and `store.id` all remain. A schemaless database with a leftover `-wal` is then reset by the first write (R-NF4-4) |
| New order: while any provenance trace remains, open returns `Missing` | `[OBS]` `has_traces_of_a_store` covers every `chess.db*` name, `backups/`, journal content; `nf4_verdict` covers provenance beside an empty db | Holds `[INF]`. With a hot rollback journal beside a non-zero schemaless db the refusal may be `Unavailable` instead `[UNV]`; still not a successful open |
| New order: when none remains, the set-aside is complete in substance | `[INF]` Non-marking entries have all moved earlier, so nothing of the old store remains. With `chess.db` absent, sidecars still count and still give `Missing` until moved | Holds for the listed names |
| Everything that marks a lost store is in the moved set (implicit) | `[OBS]` `has_traces_of_a_store` counts every `chess.db*` name; `candidates` and D-119 item 5 list only some. Missed: other `chess.db.bak*` names; `chess.db.pre-restore-<ms>[.k]` and its `-wal`, `-shm`, **which restore writes itself** (`restore.rs` `link_aside`, `link_and_clear_wal`); sidecars of `chess.db.restoring` | **False.** With `chess.db` absent, a store that was ever restored cannot finish "start fresh": every retry ends in `Missing` `[INF]`, not run. Beside an empty database, pre-restore copies alone open as a first launch `[INF]`. Fix: 5.1 |
| A power loss that reorders renames is covered by unmoved traces | `[INF]` True only if the `store.id` rename is durable before later renames, and the non-marking renames before the first provenance rename | Needs the barriers in 5.1. Behaviour under power loss on APFS stays `[UNV]` |
| No new format, lock, public API or error | `[OBS]` design below | Confirmed. New failpoint names in the test registry are the only new names |

### 5.1 Proposed rule

**Moved set:** `store.id`, `.store.id.tmp-*`, `journal/`, `backups/`, and **every root entry whose name starts with `chess.db`, except `chess.db` itself**. This is the same name test `has_traces_of_a_store` uses, so no second list can drift. `missing-*`, `logs/`, `config.toml`, `.DS_Store`, `._*` and other names stay. Nothing is deleted.

**Provenance traces (D-137), one addition:** `chess.db.pre-restore-*`. These are copies of the earlier database, like `chess.db.pre-import-*`. A first launch never writes them `[INF]`.

| Step | Action |
|---|---|
| 0 | Existing checks, journal locks, candidate list; classify **every** candidate before the first rename. A classification error moves nothing |
| 1 | Reserve `missing-<date>[-n]`; sync the data directory |
| 2 | Move `store.id`; sync the archive, then the data directory |
| 3 | Move every candidate that is not a provenance trace, in path order (temp `store.id` files, SQLite and `restoring` sidecars, other `chess.db*` names, `journal/` without content, `backups/` without entries); then sync the archive and the data directory |
| 4 | Move provenance traces, in path order: `chess.db.bak*`, `chess.db.tmp-bak-v*`, `chess.db.pre-import-*`, `chess.db.pre-restore-*`, `chess.db.restoring`, non-empty `backups/`, `journal/` with content |
| 5 | Sync the archive and the data directory; run the first-launch path |

"Content", "entries" and the provenance names must come from the same predicates as `DataDir::data_traces`, shared in code. A sync error returns an error and leaves the split state for a retry.

Costs: a retry puts the remainder in a further `-n` archive and the returned `SetAside` names only that one, so backups may sit in an earlier archive; `SetAside.moved` changes order (no consumer outside `chess-store` found `[RAN grep]`); hand-made `chess.db*` files are now moved into the archive, which changes D-119 "leaves every unnamed file" for that prefix.

Rejected: listing `bak*` and `pre-restore-*` only. It leaves the `restoring` sidecars and any later name to the same fault.

### 5.2 Related gaps found

| ID | Gap | Disposition |
|---|---|---|
| OP-W2-1 | Unnamed `chess.db*` file with `chess.db` absent blocks recovery | **Closed by the 5.1 moved set** (design only; not verified) |
| OP-W2-2 | Zero-length `chess.db` beside a non-empty `-wal`: open returns `Missing`, `create_fresh` returns `StoreExists` `[OBS]`. A dead-end offer. A set-aside cannot create this state `[INF]` | Not fixed; file a finding |
| OP-W2-3 | A refused open of an empty database still removes `.store.id.tmp-*` of dead processes (D1-01) `[OBS]` | Verification manifests exclude these scratch files |
| OP-W2-4 | The D4 claim proposal adds `journal/locks/` (D-154, GATE-112). It is not in `crates/chess-store/src` `[RAN grep]`. If built, its files must be classed as non-traces or `journal/` will always count | Add to that task's checklist |
| OP-W2-5 | U1 (replay rejection) and U2 (concurrent recovery commands) | U1: Brian, item A3. U2: RSK-S4 |

### 5.3 Restore and import after an interrupted set-aside

| Point | Finding |
|---|---|
| Restore | `[OBS]` `Job::run` reads `store.id` after the live-process check and before it verifies or stages anything; absent gives `Corrupt`. Under D-158 `store.id` is the first rename, so **every interrupted set-aside refuses restore** `[INF]`. Whether the read-only registry check can touch SQLite sidecars of an empty database is `[UNV]` |
| Today | `store.id` moves last, so a restore from an explicit backup path can start on a split directory, possibly after some journals have already moved `[INF]` |
| Import | `[OBS]` `apply_import` is a method of an opened `Store`. While open returns `Missing` there is no handle, so import cannot act on a split directory. How recovery-mode `ApplyDataImport` (architecture §5) will be built was not checked `[UNV]` |
| Next step for the user (NFR-9) | Retry "start fresh". It finishes moving the earlier data aside. Then import from a backup or export in a `missing-<date>` folder, looking in **all** such folders |
| What is lost as a function | The chance to change from "start fresh" to restore after an interruption. Moves recorded only in archived journals are then replayed by no built command `[INF]`; their bytes stay in the archive. A completed "start fresh" has the same limit today |
| Error shown | Restore returns the existing `Corrupt`, which can read as "the backup is bad". The recovery text must mention "start fresh" for any restore failure in this state, since the App cannot tell the causes apart without a new error (G2) |
| Alternative | Let restore find the identity in an archive, or move `store.id` back first. More code and a new recovery rule; not recommended |

Brian decides at G2 whether to accept this.

### 5.4 Design properties that D-158 provides (input to DAT-8 and `.3.81.8`)

| ID | Property (design claim, `[INF]`, unverified) |
|---|---|
| P1 | No state left by an interrupted set-aside opens as an initialized store carrying the earlier store identity |
| P2 | While any provenance trace remains, no initialized store is returned |
| P3 | When an initialized store first becomes possible, no earlier-store data of the moved set remains in the data directory (empty layout folders and temp `store.id` files may) |

A DAT-8 sentence that only forbids first launch while marking data remains does not require the reorder: with an empty database, `store.id` is not marking data. If the requirement is to require it, it needs the substance of P1.

### 5.5 Power loss and volumes

The rename and sync sequence of 5.1 has **no** power-loss or other-volume evidence. Acceptance given for the CR-45 marker path (`.22.11`, `.22.12`) does not carry over. Design view: re-scope both to this sequence, or open replacements, for Brian to disposition (RSK-S6). `.22.13` and `.22.14` concern the lock and pre-marker state; concurrency stays as RSK-S4. Nothing here accepts a risk.

## 6. Document changes (old and new text)

New decision numbers: D-154 to D-157 are held by the D4 claim proposal `[OBS]`. This delta uses **D-158** and **D-159** and Addendum P (§11.4.24); confirm they are still free when applying (CR-53 runs in parallel). D-100, D-119, D-126, D-127, D-137 rows are not rewritten.

### 6.1 `docs/architecture.md`: set-aside

**Old (§11.4.20, create_fresh item 7):** "**Order and crash behaviour.** The data directory is synced (`F_FULLFSYNC`) after the last rename, and so is the new `missing-` directory. Order: `journal/`, `backups/`, the `chess.db*` entries, `store.id` last. ... Any trace left in the data directory still makes `Store::open` answer `Missing`, so the user is asked again; a second `create_fresh` creates `missing-<date>-2` for the remainder."

**Old (item 5, fragments):** "every `chess.db.bak-v*`"; "**Not moved:** `missing-*` directories, `logs/`, `config.toml`, `.DS_Store`, `._*` and any file this crate does not name."

**New row in §11 (D-158):**

> | D-158 | Set-aside moved set, rename order and traces (CR-54; amends D-119 items 5 and 7, as confirmed by D-136 and read with D-127; amends D-137; replaces for set-aside the choice at `chess-a0r.3.81.8.3` that an interrupted operation stay non-openable until safely resumed; G2) | Move every root entry starting `chess.db` except `chess.db`, with `store.id`, temp id files, `journal/`, `backups/`. `store.id` first, then entries that are not provenance traces (D-137), then provenance traces, with directory syncs after archive reservation, after `store.id`, before the first provenance trace and after the last rename. `chess.db.pre-restore-*` is added to the provenance traces. A retry does not resume the same archive; once no provenance trace remains the directory may open as new. After an interruption restore is refused until "start fresh" is retried. No marker, new lock, stored format, public API or error. Design for DAT-8, including (a) and (b) | Forward-only intent marker and root lock (CR-45; withdrawn); keep `store.id` last (an empty database can be accepted as new with old identity or sidecars left); add names one by one (drift) | `<approval>` |

**New §11.4.24 (Addendum P)** holds the table of section 5.1, the sentence "While any item that marks the earlier store as lost remains, `Store::open` does not return an initialized store; once none remains the set-aside is complete and a new identity is written", the cost sentence (further archive on retry), and "Behaviour under power loss and on other volumes is not verified". Add under items 5 and 7: "*Dated note `<date>`: amended by D-158 (§11.4.24).*" Addendum P also states the restore and import effect and next step of 5.3, and that D-137's provenance list gains `chess.db.pre-restore-*` (D-137's row is not rewritten). Add a §11.3 door row: D-158, order two-way; the provenance addition becomes one-way at the first release, as D-137's classification does; signal: an interruption test shows an accepted open with a marking item left.

### 6.2 `docs/architecture.md`: §4.4 and CR-48 FF-3

**Old:** none. **New note after the Addendum I note under §4.4, with row D-159:**

> *Addendum P note (D-159).* c-c has no draw reply: `Policy::check` answers `state_not_allowed` for `RespondDraw` in every unfinished c-c state (`voided` and `game_over` first), `allowed_actions` never lists it, and replay rejects a c-c `DrawOffer` fact with `WrongState`. D-100 is unchanged: the `draw_*` reasons name offer problems only.

> | D-159 | c-c draw reply and replay (CR-54; GATE-115; G2) | As the §4.4 note. No legacy journal handling while ASM-SCOPE-1 holds | `draw_not_available` for the reply (contradicts D-100's second sentence); revert | `<approval>` |

**CR-48 FF-3 edit** (direction approved by Brian, `chess-a0r.3.109`; include only if A7). Define once, in the §9 FF-3 row:

| Place | Old fragment | New fragment |
|---|---|---|
| §9 FF-3 | "Property test: `record_to_fact(fact_to_record(f, ctx)) == f` for every `Fact` variant," | "Property test: `record_to_fact(fact_to_record(f, ctx)) == C(f)` for every `Fact` variant, where `C(f)` is `f` except that a `Move` with `think_ms: None` becomes `think_ms: Some(0)` (CR-48; the stored integer, payload and `journal_version` are unchanged)," |
| §5.7 `JournalCodec` row | "`record_to_fact(fact_to_record(f)) == f`" | "`record_to_fact(fact_to_record(f)) == C(f)` (`C` defined at §9 FF-3)" |
| §7.6 "Conformance" bullet | "checks `record_to_fact(fact_to_record(f, ctx)) == f` (FF-3)" | "checks `record_to_fact(fact_to_record(f, ctx)) == C(f)` (FF-3, `C` at §9)" |
| §7.6 "One fact, one record kind" paragraph | after "needed to rebuild it." | add: "(One value is not kept distinct: an absent `think_ms` is stored as 0 and read as `Some(0)`; see `C` at §9 FF-3.)" |

D-78's `seed_from_facts` treats absent and zero alike `[OBS totals.rs, per CR-48 SA review]`. The App SDD wording is `i82.3` (W7); `.114.2` must check the two agree.

**Addition to `i82.4` acceptance:** "At least one `Move` record fixture with integer `think_ms = 0` whose provenance is recorded (producing commit and generator, or hand construction against §7.6) decodes to `Some(0)` and re-encodes to the same payload bytes. Under ASM-SCOPE-1 no released journal exists, so the fixture is repository-made and proves nothing about other journals."

### 6.3 `docs/design/SDD-chess-domain.md` (amendment 1.0.3)

| Place | Change |
|---|---|
| 3.11.5 row `RespondDraw{by, actor}`, Rule cell. Old: "state DrawOffered; the offeree answers (a human by command, a computer by the engine path)" | New: "not c-c; state DrawOffered; the offeree answers (a human by command, a computer by the engine path)". Reason cell: append "(*1.0.3, D-159:* also every c-c case)" |
| 3.11.5 notes, new (d4) | "*1.0.3 (D-159).* In c-c, `RespondDraw` is `state_not_allowed` in every unfinished state, a supplied `DrawOffered` context included; global rows take precedence; `draw_not_available` is not used for a reply." |
| Replay rules (beside the "`Clock` fact after a finished state" bullet) | "A `DrawOffer` fact in a c-c game is rejected: after the state gate and before any change, `ReplayError::WrongState { state }`. The valid prefix is kept." |
| IFP-DOM-1 | No change: signatures, types and reason set unchanged |
| Section 7 | New `UT-DOM-131` (c-c `RespondDraw` across all unfinished states, both sides and actors, and `allowed_actions`) and `UT-DOM-132` (replay rejects a c-c `DrawOffer`, both offerers, prefix kept). Trace PLY-5, DD-DOM-004 |
| Change log | Row "1.0.3, `<date>`, G2 (GATE-115, CR-54, D-159)", listing the above; states what was and was not reviewed |

### 6.4 `docs/design/SDD-chess-store.md`

| Place | Change |
|---|---|
| §3.5.1 layout row `missing-<date>/` and the dated note of 2026-11-11 (D-119) below the table | Keep verbatim; append "*(Moved content and order amended by note 36, D-158.)*" |
| Note 14, old (5) fragments "every `chess.db.bak-v*`" and "every unnamed file"; old (6) "It syncs the data directory and the `missing-` directory after the last rename, with `store.id` moved last."; old sentence "a crash between renames leaves the traces split ... and `Store::open` answers `Missing` while any trace remains." | Keep verbatim; append "*(Items 5 and 6 and the interruption sentence are amended by note 36.)*". Its CT-ST-016 list: "a kill between two renames" is extended by note 36 |
| **New note 36** | "*36. Set-aside order (CR-54, D-158; G2; `<date>`).*" followed by "Designed to meet DAT-8, including (a) and (b); not verified", the section 5.1 moved set, trace addition and table, the costs, the 5.3 restore and import effect, and: "While any item that marks the earlier store as lost remains (with `chess.db` absent the traces of 7.1; with an empty or schemaless `chess.db` the provenance traces of note 29), `Store::open` returns no initialized store. CT-ST-016 gains interruption after reservation, after each rename and at each sync, by injected error and by process kill, for `chess.db` absent and empty, with a path and byte manifest. Proposed failpoint names `set_aside.after_reserve`, `set_aside.after_rename`, `set_aside.sync` join the registry of note 18 and are wired, or listed as pending with owner and bead (D-143). Power loss and other volumes are not tested." |
| Note 22 | Consistent: its trace list is already superseded by note 29. No change |
| Note 29 | Its provenance list gains one name. Append "*(Note 36, D-158: `chess.db.pre-restore-*` is added; the list also drives the set-aside order.)*" |
| Note 33 | Consistent (unique archive, suffixes, rename only, no deletion, empty db stays). Its parenthesis on applicable traces is read with note 36; no text change |
| Note 35 (heading, "Boundary and precedence" to "Rollback, release and evidence") | Insert above: "**Superseded by CR-54 (`<date>`), history only, not binding.** No marker, intent file, root-wide lock or launch floor is designed or required. CT-ST-091 to 093 and IT-DAT5-01 are withdrawn, never run, never reused. See note 36." |
| Both CR-51 sections ("CR-51 B15 first-open recovery design" and its correction pass, to the end of the file) | Same banner form: "Superseded by CR-54; history only. The review findings in them are moot except the replay-rejection question (U1)." |
| DD-ST-005 row. Old: "DAT-8 (CR-49 alignment, review pending)" | New: "DAT-8 (restated by CR-54; note 36)" |
| Change log | Row for note 36 and the supersessions; the CR-49 draft row stays |

### 6.5 `docs/design/SDD-chess-app.md`

| Place | Change |
|---|---|
| §11.6, paragraphs "CR-49 / DAT-8 alignment" and "CR-49 R01 correction for §7.4" | Insert above: "**Superseded by CR-54 (`<date>`), history only.** The App sees no intent state. `StoreMissing` leads to `CreateFreshStore` as before, and after an interruption the same command finishes the work. Its result names the archive of that call only; the user text must say that earlier `missing-<date>` folders may also hold data, backups included. After an interrupted set-aside `RestoreBackup` fails with the existing `StoreCorrupt` mapping and changes nothing (to be verified), and import needs an opened store. For any restore failure while in `StoreMissing`, the message also says: choose \"start fresh\" to finish, then import from a backup or export in a `missing-<date>` folder (NFR-9). DAT-8 is met by not reporting a successful first launch while `Store::open` reports a missing store. IT-DAT5-01 is withdrawn; the replacement case is V54-03 (provisional)." The CR-43 paragraph of §11.6 stays |
| Both CR-51 sections ("CR-51 B15 first-open coordination", correction pass, `[Review Board]`) | Same banner. `resume.rs` order is unchanged; U1 stays as ruled or open |
| UT-APP-30, §11.4 F-A07 mapping | No change |
| Change log | One row; the CR-49 draft row stays |

Requirement text, the Decision Log, trace files and `functional_decomp.md` belong to the redline (W1).

### 6.6 Coordination with the redline (compared with redline 0.2, sha1 `76d77765`)

Redline 0.2 states DAT-8 with a main sentence, (a) new identity, (b) preservation, and one term definition. This design agrees with that text. D-158 is meant to meet it: P1 gives (a); moving everything before the last provenance trace, and deleting nothing, gives (b) `[INF]`, unverified.

| Redline 0.2 item | Answer |
|---|---|
| Section 9, M-1 to M-3, M-5, M-6 | Addressed in this version: 5.1, 5.3, 6.1, 6.4, 6.5, 10 |
| Section 9, M-4 | D-158 and Store note 36 cite DAT-8 and its (a) and (b) as the requirement met; the App banner cites DAT-8 |
| A-54-3 and A4b | Recommended: **yes**, `chess.db.pre-restore-*` is a provenance trace. If Brian says no, it is still moved (in step 3), the D-137 amendment drops, and an empty database beside only these copies still opens as new, copies untouched |
| V54-01 | Fixtures per provenance kind include `pre-restore` if A4b is yes |
| V54-04 | Its example of a finding, unnamed `chess.db*` files, no longer applies: 5.1 moves them. **SE to adjust** |
| V54-06, import | Import cannot run without an opened store (5.3) `[OBS]`; recovery-mode App behaviour `[UNV]` |

## 7. Consumer impact

| Consumer | Impact |
|---|---|
| `chess-app` `EngineGateway::computer_draw_decision` | Calls `Policy::check(RespondDraw)` `[OBS]`. In c-c it stays denied; the audit reason string is `state_not_allowed` (at `b01458c`: `draw_not_available`). `ut_app_05` asserts allowed or not, not the reason `[OBS]`; it cannot be re-run until `chess-app` compiles |
| Protocol and front-ends | No new code or shape. Through `Game`, a c-c reply already answers `state_not_allowed` |
| `chess-app` resume | A c-c `DrawOffer` journal gives `ResumeAppError::Replay`; nothing is recovered (U1). The store applies `DrawOffer` to no row `[OBS repo/apply.rs]`, but later facts in such a journal may already be projected `[INF]` |
| `JournalCodec`, journal format | Unchanged |
| `Store::create_fresh` callers | None outside `chess-store` `[RAN grep]`. Signature, errors and `SetAside` shape unchanged |
| `RestoreService::restore`, import | No code change; changed reachability on split directories (5.3) |
| `Store::open` | Empty database beside only `chess.db.pre-restore-*` changes from first launch to `Missing` |
| Not searched | External or custom callers of the libraries |

## 8. Rollback

| Part | Rollback |
|---|---|
| c-c policy and replay | Before acceptance revert the four files to `main` (option D). No data migration while ASM-SCOPE-1 holds |
| Set-aside order and traces | Revert `fresh.rs`, the one predicate in `datadir.rs` and their tests; no stored format changed. Directories split by either order stay readable files; nothing was deleted |
| Documents | Remove by a further dated amendment; IDs D-158, D-159, UT-DOM-131, -132 are not reused |
| After ASM-SCOPE-1 expires | Removing or loosening replay acceptance becomes a compatibility decision; the order change stays two-way |

## 9. Gate classification

| Item | Class | Reason |
|---|---|---|
| c-c policy result and replay acceptance | **G2** | Public semantics of `chess-domain` consumed by `chess-app` (SWE-001 Q2); Q9 |
| D-158 order, wider moved set, added provenance name, restore effect | **G2** | Amends D-119 and D-137; data-directory and recovery behaviour. The provenance classification becomes one-way at first release, so settle it now |
| FF-3 edit | **G2** | Contradicts the earlier architecture claim (Q7); direction approved at `chess-a0r.3.109`, text not yet |
| Requirement changes | CR approval | Redline |
| G3 | **No trigger found** `[INF]` | No stored format, file name written, public command or exit code changes; `missing-<date>` naming unchanged. Replay now refuses a record sequence `main` accepts; I do not read that as a format change **only because of ASM-SCOPE-1**. W3 and Brian should confirm. If A2 is not confirmed, this classification and section 4 item 1 fail |

Approver for G2: Brian Prascher at `chess-ama` (item A4). No gate is passed by this document.

## 10. Verification list (all planned, none run except section 2)

| # | Check | Pass criterion |
|---|---|---|
| 1 | Full `cargo test -p chess-domain` with `RUSTFLAGS=-D warnings`, offline | 0 failures. Predicted from the model: 0 reachable differences; 24 full-product differences closed by the oracle edit `[INF]` |
| 2 | Independent table unchanged | Byte-identical to `b01458c`; no `KNOWN` row added |
| 3 | UT-DOM-131, UT-DOM-132; existing h-h and h-c draw cases | Pass |
| 4 | `fmt --check`, `clippy -D warnings` for both crates | Clean, or failures reported as they are |
| 5 | Set-aside interruption: every boundary of 5.1, injected error and process kill, `chess.db` absent and empty, with each provenance kind alone and all together | While a marking item remains, no initialized store and no new `store.id`; retry completes; path and byte manifest shows nothing lost or overwritten (OP-W2-3 scratch excluded); new identity differs |
| 6 | Order assertion on `SetAside.moved` | `store.id` first; every entry that is not a provenance trace before any provenance trace |
| 7 | A `chess.db.bak` file without `-v`, `restoring` sidecars, an unnamed `chess.db.old`, and copies left by a **real restore** (`pre-restore-*` with `-wal`/`-shm`); each with `chess.db` absent and empty | Absent database: all moved, "start fresh" completes. Empty database with only pre-restore copies: open returns `Missing`; then "start fresh" completes |
| 7a | Restore from a valid backup on each interrupted state | Fails; path and byte manifest unchanged (OP-W2-3 excluded) |
| 7b | Import on each interrupted state | No store handle, so nothing changes; after retried "start fresh", import from the archived backup works |
| 7c | First-launch kill campaign with the amended traces | No refusal of a killed first launch |
| 8 | Sync-error injection at each barrier | Error returned; no initialized store while a marking item remains |
| 9 | Full `cargo test -p chess-store`; offline gate | Result reported as it is. Four D4 recovery tests (`.3.84`) and the `chess-app` compile failure are separate |
| 10 | Re-review of `.3.81.6` and `.3.81.7` | Fresh reviewer |
| 11 | CR-48 fixture (6.2) | As written |
| 12 | Independent code and oracle review (`.114.6`) | Three distinct invocations as in 3.4 |

Not covered: power loss, supported volumes, concurrent recovery commands.

## 11. Unresolved, assumptions, not analyzed

| ID | Item | Owner / needed by |
|---|---|---|
| ASM-SCOPE-1 | Premise of sections 4, 8, 9 | Brian, A2 |
| A4 | Result table option (A, B, C or D); the moved set, the added provenance trace and the restore refusal | Brian at `chess-ama` |
| U1 | Replay rejection and DAT-7. If deferred, **no requirement keeps the journal bytes meanwhile**; the DAT-7 base statement does not say it | Brian, A3 |
| OP-W2-2 | Recovery dead end (zero-length db with `-wal`) | PM to file a finding |
| OP-W2-6 | Whether review `.3.12.29` still covers `game.rs` at `b01458c`; recommend `.114.6` re-reviews the whole four-file diff | PM / reviewer |
| OP-W2-7 | Task text changes (11.1) | PM |

### 11.1 Task changes this delta needs (to be applied on approval, by the PM)

| Task | Change |
|---|---|
| `.114.4` | Split the oracle edit to a different invocation (3.4); add a dependency on `.114.2` |
| `.114.5` | Point to this delta as approved, not to SA assessment section 3. Scope: `fresh.rs`, one predicate in `datadir.rs`, failpoints (D-143). Acceptance: while a marking item remains no initialized store; after the last one the set-aside is complete (not "`Missing` after every rename"); section 10 items 5 to 8 and 7a to 7c |
| `.114.1` | Include the `RELEASE_NOTES.md` entry for the applied amendment |
| `.114.2` | Sections 6.1 to 6.5, including the Store SDD layout row and D-119 note |

Not analyzed: the Store path needed for U1; restore and import against split states; other crates' tests; CR-47 and CR-53. Not verified: the 864 count in Rust; any behaviour of the proposed order, moved set, trace addition or restore refusal; APFS rename and sync ordering under power loss. No Mermaid is added or changed.

## Change log

| Version | Date | Change |
|---|---|---|
| 0.1 | 2026-12-02 | Initial design delta for CR-54 package 1 (work order W2) |
| 0.2 | 2026-12-02 | Correction round for review CR54-IR-01: dispositions (1a); moved set now every `chess.db*` entry but `chess.db`, replacing the v0.1 `bak*`-only widening; `pre-restore` added to provenance traces; restore and import effect (5.3); properties and power-loss note (5.4, 5.5); D-158 wording and supersessions; App, Store SDD, verification and task changes. c-c analysis and recommendation unchanged |
