# D4 resume, startup and close: one claim protocol, one lock order

| Field | Value |
|---|---|
| Stance | **Architect** (author). This is a design for the next D4 fix round. It is not reviewed by the Review Board stance and approves nothing. No gate, no G2 or G3 item is approved here. |
| Baseline | B6. Gate under discussion: GATE-112 (D4), tier G3 (PENDING, Brian Prascher). |
| Date | 2026-11-25 |
| Inputs read | `review-chess-store-D4.md` (D4R-01..), `review-chess-store-D4-fixes.md` (D4F-R01..R07, mutation table), `step2-store-D4-evidence.md` ("Fixes 2026-11-25"), SDD-chess-store 3.7.3, 3.9.x, 3.11.3 (steps 1-3, windows a-f, dated notes), 3.11.6; architecture D-64..D-72, D-78, D-82, D-83, D-87, D-110, D-141, D-153; code `journal/{recover,files,writer,rebase}.rs`, `repo/resume.rs`, `store/d4.rs`, `datadir.rs`, `fault.rs` |
| Evidence | `[OBS]` read in this session. `[INF]` reasoned from the code and the reviews. `[UNV]` not run. **I ran no code, no test, no race.** Every claim about behaviour under interleaving is an argument, and the test plan in section 7 is what turns it into evidence. |
| Mermaid | None used (tables only). Not applicable. |

## 0. Summary

Three fix rounds on D4 each closed one race window and exposed the next (D4R-01, then D4F-R01..R06). The cause is one design choice: the per-game **mutual exclusion lives on the journal inode, and the journal inode is renamed by the very operations it is meant to guard** (`<uuid>.jnl` to `damaged/`, `.rebase` to `<uuid>.jnl`, `<uuid>.jnl` to `done/`). A lock on an object that moves is found by name, so every claimant must resolve a name, lock, and re-check that the name still is the file. When there is no file there is nothing to lock, so the engineer added a second claim by name (`create_new` of `.rebase`), which exists for a moment before it is locked. Each gap between "found it", "locked it" and "read the row" is a race window.

The redesign is one rule:

> **Every actor that reads or changes any file or row of a game first takes the game's claim, an exclusive `flock` on a stable per-game lock file that is never renamed, replaced, written or removed. A live writer holds the claim for its whole life. Nothing else is locked.**

With that rule the files of a game change only under the claim, so everything a claimant reads under the claim (row, directory state, journal bytes) is stable until it lets go. Locking, identity re-checks, the `.rebase` claim, the retry loop and the `NotFound` tolerance all become unnecessary and are deleted.

**Needs Brian G2/G3: yes, G2** (a new data-directory name, `journal/locks/<uuid>.lock`; D-83 and the lease text of SDD 3.11.6 change). **No G3 item:** no journal byte, no database column, no existing file name and no public signature changes. Details in section 8.

## 1. Why the current claims fail (root cause per finding)

| Finding | What the claim was | Why it failed | Closed by |
|---|---|---|---|
| D4R-01 two live writers, resume of a row with no journal | `flock` on `<uuid>.jnl`; none exists yet | No file, so nothing to lock. Two resumers decide "no file" on stale information, one builds a journal the other then moves. | Claim exists before any decision (C0). |
| D4F-R01 writer on a file now in `damaged/` | `create_new(.rebase)` then `flock` on the new inode | Between create and lock another resumer locks the fresh empty file, "settles" it to `damaged/`. The creator then locks **its inode, which now lives in `damaged/`**, while `swap` links the **name** `.rebase`, which is another resumer's file. A lock on an inode and a link by name disagree. | There is no `.rebase` claim and no inode lock. Names change only under C. |
| D4F-R02 stale row after the game ended | claim taken after the row was read | The claim protected the *name* `<uuid>.jnl`, not the *plan*. | Row read at C1, after C. Step 2 is also a compare-and-swap (C5). |
| D4F-R03 both resumers `WriteFailed{NotFound}` | one resumer settles a file the creator removes | A file vanishes between `symlink_metadata` and `read` because two parties both think they may move it. | One party can move at a time. `NotFound` under C is a bug, not a race. |
| D4F-R04 false damage record | a locker "settles" a creator's fresh `.rebase` | Same cause as R01. | A `.rebase` is examined only by a claimant, and never while another claimant builds it. |
| D4F-R05 spurious `Locked` | `lock_open` identity check (name no longer the locked file) | The lock followed a moved inode. | No identity check exists. `Locked` means "another process holds the game". |
| D4F-R06 witness rejects a complete `.rebase` | `last.seq >= row.journal_seq` | The row can be ahead of a complete file (Clock records). | New rule, section 6. |
| D4F-R07 test gaps | | | Section 7. |

## 2. Actors and the objects they touch

Objects (per game `g`; `J` = `journal/<g>.jnl`, `R` = `journal/<g>.jnl.rebase`, `X` = `journal/damaged/<g>.<k>.jnl`, `XR` = `journal/damaged/<g>.<k>.rebase`, `D` = `journal/done/<g>.jnl`, **`L` = `journal/locks/<g>.lock` (new)**, `ROW` = `GAME` row with `status` and `journal_seq`, `MOVES` = `MOVE` rows).

| Actor | Role | Reads | Writes or moves | Holds the claim |
|---|---|---|---|---|
| **Resumer** (`open_for_resume`, any process) | becomes the writer | ROW, MOVES, J, R, D, X names | R (create, remove), J (truncate torn tail, link in), J to X, ROW (`apply_reconcile`, `apply_records`) | from C0 until it returns a writer (then the writer holds it), or until it fails |
| **Startup scanner** (`startup`, one game at a time) | repairs and releases | same | same, plus J to D (`finish_close_final`), removal of a header-only J of a game with no row | from C0 to the end of that game's work, then releases before the next game |
| **Live writer** (`JournalWriter`) | appends records | its own J handle | J contents (append), `close_final`: J to D | for its whole life, from creation or resume to drop |
| **Closer** (`close_final`, or the scanner's finish of a final game) | moves J to D | J, D | J to D | already holds it (the writer), or took it as a scanner |
| **A second process** | any of the above | | | competes for the same `L` with `flock`; the kernel decides |
| Prober (`MoveJournal::probe`, `Lease::probe`) | "is the game open elsewhere" | `L` only | nothing | takes it for an instant and lets go |
| Future movers (backup collection of `D`, restore, `unrestored/`, game delete) | not in code today `[OBS grep: no other file mover]` | | | **must take it** (rule R-CL, section 4) |

Advisory readers do not claim and must tolerate a vanishing file: `startup`'s `list_games` and `order_key` (read-only hints for ordering) and backups copying `done/`.

## 3. The claim

**Object.** `journal/locks/<g>.lock`. Opened with `OpenOptions::new().read(true).write(true).create(true)` (no `create_new`, no truncate), mode `0600`, close-on-exec. It is empty, it is never written, never synced (a lost lock file is recreated by the next `open`; its loss is harmless), never renamed, replaced or removed by the store. The directory `journal/locks/` has mode `0700` and is created with the data-directory layout, and lazily by `acquire` if missing.

**Primitive.** `flock(LOCK_EX | LOCK_NB)` through `std::fs::File::try_lock`, as today, with the existing 40 x 2 ms grace (`lock_with_grace`, B-R04), which now only covers a prober or another claimant that lets go within microseconds. `flock` is per open file description, so two opens in one process also exclude each other (in-process races are testable deterministically). The kernel releases it at process death, including `kill -9`, so "another process can take over immediately" (DAT-4, TBD-28 = 0 s) is kept `[INF]`.

**Why a new object and not an existing one.** Any name that the protocol renames cannot carry the lock (section 1). The alternatives with no new name:

| Option | New name | Verdict |
|---|---|---|
| Lock the `journal/` directory descriptor (one global claim) | no | Rejected. The claim is held across a database read and write (up to 5 s per wait, 10 s scan budget); every close and resume of every other game would wait or fail for a scan of one game. Spurious `Locked` on `close_final`. |
| Stripe of N fixed lock files | yes (fixed names) | Rejected: a live writer holds the claim for the whole game, so unrelated games sharing a stripe would block each other. |
| A claim row in SQLite | no | Rejected: needs a crash-cleanup protocol (heartbeat staleness, 30 s `ESTIMATE`), and a stale row blocks a resume for that long after `kill -9`. The `flock` is released at once. SDD 3.11.6 already says "the lock, not the row, decides". |
| **Per-game lock file (this design)** | **yes** | Chosen. One empty file per game, stable inode, kernel-released on death. |

**Residual cost.** One empty file per game that ever had a journal; never deleted by this protocol. `ESTIMATE`: a user with 10,000 games has 10,000 empty files (inode cost only). Retiring them (for example when a game is deleted, under the claim) is a later, separate decision, not required now.

**Does the writer hold the claim for its life? Decision: yes.** The writer *is* the claim holder. Alternatives:

- *Claim only for resume, close and scan, writer holds its own journal lock (as today).* Then a claimant must probe the writer's lock as a second step under the claim, there are two locks and a lock order between them, and the writer's close must take the claim while already holding the journal lock (an order inversion that needs a try-lock and can fail while a scanner is merely looking). Two locks to reason about is what produced the present state.
- *Writer holds both.* The journal lock would be redundant and untested dead weight.

With one lock the writer's journal inode is no longer locked at all. `JournalWriter` owns the open claim file and its append handle, and releases the claim last (after the append handle is closed and after `close_final`'s directory syncs).

## 4. The protocol

### 4.1 Lock order and rules

```
C  claim (L, flock, try + 80 ms grace)         -- always first, never waited for beyond the grace
 < store-thread queue of the game (D3-09 flush)  -- inside resume_row / apply_*
 < database read, then database write            -- one transaction at a time
 < file operations that the plan needs           -- only the ones listed in 4.2
release C last (or hand it to the returned writer)
```

- **R-ORD.** `C` is acquired before any other lock and before any read of the row, any `stat` or `read` of `J`, `R`, `D`, `X`. Nothing that holds the database write lock, or runs on the store thread, ever waits for `C`. (No store-thread code path takes `C` today `[INF]`; keep it so.) Hence no cycle with the database.
- **R-TRY.** `C` is only ever acquired by try-lock with the grace. No claimant blocks. So two claims held by one task (a game session opening a second game) cannot deadlock. The scanner holds exactly one claim at a time.
- **R-CL.** Every actor that creates, renames, links, truncates or removes `J`, `R`, `D`, `X`, `XR`, or writes `ROW` or `MOVES` for a game with a journal, holds `C` of that game. The code enforces it by type: the functions that do these things take `&Claim` as a witness argument (zero cost).
- **R-LOSER.** A claimant that does not get `C` returns `Locked` (resume: `ResumeError::Journal(Locked)`; scan: `Held`; create: `Locked`; probe: `Held`) and has touched nothing. After `C` is held, **no step of the protocol can fail because of another claimant**. An `AlreadyExists` or `NotFound` on a name the claimant itself surveyed under `C` is a violation of R-CL by someone else (a person, a tool, a bug): it is reported as `WriteFailed` and trips a `debug_assert!`, and it is never retried or masked.
- **R-NOREC.** No step is retried because "someone else did it". `RACE_ATTEMPTS`, `Ok(None)` and the `no_file_seen` re-decision are deleted.

### 4.2 Steps (resume and scan share them; the intent only changes what C3 does with the result)

| Step | Under C | What | Failure leaves |
|---|---|---|---|
| **C0 claim** | acquires | open `L`, `try_lock` with grace. Fail: `Locked`, return. | nothing |
| **C1 row** | held | `resume_row(game)` after the game's queued batches. No row: resume is `NotFound`; the scan removes a header-only `J` that names this game and store, and lets go. Remember `row.status`, `row.journal_seq` as the **witness** `(S0, V0)`. | nothing |
| **C2 survey** | held | One function `survey` looks at the directory once and acts on `R` first: **`J` present and `R` present**: remove `R` (windows a, b, f), sync `journal/`. **`J` absent and `R` present**: apply the rule of section 6 (install, discard quietly, or move aside). Then check `D` (absent, same file, different file) and read `J`. Everything it saw stays true until C7. | `R` handled, `J` untouched |
| **C3 decide** | held | The existing case table (module comment of `recover.rs`) on `(row, J bytes)`. Final row and `D` the same file: finish the close (remove `J`). `D` a different file: scan reports `DoneNameCollision`, nothing is touched. Intent `Startup` and fates that need no write: stop. | nothing |
| **C4 step 1** | held | rebase only: build the new bytes, write `R` with `create_new` (a failure here is an invariant violation, 4.1), fsync file and `journal/`. **No lock on `R`.** | `R` partial or complete beside `J` (window a) |
| **C5 step 2** | held | `apply_reconcile(plan, journal_seq = N)` as one transaction, **conditional on the witness**: `WHERE status = S0 AND journal_seq = V0`, same transaction. Zero rows matched: `Stale`. `Stale` means a writer that does not take `C` changed the row (abort, void, finalize without a writer, an admin call): go back to C1 **keeping `C`**, at most 3 times, then `StoreError::Busy`. | window (b) |
| **C6 step 3** | held | `J` to `X` (link, remove), sync both dirs; link `R` to `J` (no replace), remove `R`, sync `journal/`. Exactly the order and sync points of D-110. `hard_link` `AlreadyExists` here is an invariant violation. | windows (c), (e), (f) |
| **C7 hand over** | held | Resume: the writer takes the claim with it. Scan: finish the close if the fate says so (still under `C`), then drop the append handle, then the claim. | |

The scan and the resume differ only after C3. The resume returns a writer that owns `C`. The scan drops it.

### 4.3 The closer

`close_final` (the writer's, or the scanner's `finish_close_final` on a final game) runs under `C`: `link(J, D)` no replace, failpoint `journal.close_final.linked`, `remove(J)`, sync both directories, **then** the append handle closes, **then** `C` is released (new failpoint `journal.close.before_release` sits between the syncs and the release). A claimant that wins `C` afterwards finds `J` absent, `D` present and the row final, and does nothing. The crash windows of B-R03 are unchanged (two names, same inode: the next claimant removes the old name).

Order at game end (D-72) is unchanged: `GameEnd` applied to the database, then the close. The writer holds `C` across both. This is why R02 cannot recur for a normal game: a stale resumer cannot hold `C` while the game is being finished.

### 4.4 Invariants

| ID | Invariant | Why it holds |
|---|---|---|
| I1 | At most one live writer per game. | A writer exists only while a process holds `C` in `flock` exclusive mode. The kernel allows one holder. |
| I2 | A live journal is never moved or removed by anyone but its writer. | Every mover holds `C` (R-CL); the writer holds it for life, so any other mover loses at C0. |
| I3 | Every acknowledged record is in `J`, in `X`, in `D`, in `XR` or in the database. | Moves are `link` (no replace) then `remove`; a crash leaves two names, never zero. `X`, `XR`, `D` are never deleted by this protocol. `R` is removed only when `J` exists beside it or its bytes equal the rebuilt file (section 6). |
| I4 | The writer's append handle and the name `J` are the same inode for the writer's whole life. | The name changes only under `C`, the writer holds `C`. The test asserts `fstat(fd).ino == stat(J).ino` after every resume (this is the exact symptom of D4F-R01, "writer appended seq 6 but the live name ends at 5"). |
| I5 | No claimant decides on a state another claimant can change. | All names and rows of the game change under `C` (I2) or through the conditional step C5. |
| I6 | `L` is never moved, replaced or removed. | No code path does; it is the only object in the protocol with that property, and the whole design depends on it. A test greps the crate for any `remove_file` or `rename` of a lock path. |

### 4.5 What the claim protects against, and what it does not

Protects against: two resumers, a resumer and a scanner, a scanner and a closer, a resumer and a live writer, any two processes, with any scheduling pause (including `SIGSTOP`) at any point after C0; a stale row held across the pause (C1 is after C0).

Does **not** protect against:

1. Actors that ignore it: a person moving files in `journal/`, a backup tool that moves rather than copies, a future collector that does not take `C`. Mitigation: R-CL by type for the code, and the `DoneNameCollision` style reporting for what is found.
2. Database writers that do not take `C`: `abort_game`, `void_unreadable_game`, a live `finalize_game` for a game with no writer, `reset_player`. C5's compare-and-swap covers the plan application. It does not make those calls exclusive of a resumer. Open question OQ-1 (section 9): should they try `C` too?
3. A holder that is alive but wedged (SIGSTOP, deadlock in the app): the game stays `Locked`. That is the correct answer for a writer; for a scanner it is bounded by the 10 s budget and the 5 s database wait.
4. A filesystem where `flock` is not exclusive (network volumes) `[UNV]`. The data directory is assumed local APFS.
5. Power loss reordering: unchanged, covered by the fsync points of D-110 and the windows a to f.
6. Two writers inside one process through different `Store` handles: they exclude each other (per open file description), so this is protected.

### 4.6 Crash safety and a dead holder

| Crash point | State left | Next claimant |
|---|---|---|
| holder dies anywhere | `flock` released by the kernel at once | gets `C` at once; no stale claim exists |
| after C0, before any change | nothing | proceeds |
| mid step 1 | `J` (old) + partial `R` | C2 removes `R` (window a) |
| after step 1, before step 2 | `J` + complete `R`; or, no-file rebase, only `R` | `J` present: remove `R`. `J` absent: section 6 |
| after step 2, before 3a (b) | `J` old, `R` complete, `row.journal_seq = N` | remove `R`, rebuild same bytes, step 2 changes nothing |
| after 3a (e) | `J` and `X` one inode | `move_aside` finishes 3b |
| between 3b and 3d (c) | `X`, `R` complete, `row.journal_seq = N` | `J` absent, section 6 installs `R` |
| after 3d (f) | `J` and `R` one inode | remove `R` |
| after the close link | `J` and `D` one inode | finish the close |

These are windows a to f of 3.11.3 unchanged. The claim adds none, because it has no state on disk beyond an empty file.

## 5. File state transitions

Notation: `-` absent. `J*` the damaged old file; `J'` the rebased file. "Under C" is implied for every row. Rows are what survey (C2) and the steps do.

### 5.1 `.rebase` lifecycle (rebase of a damaged journal: J* exists)

| # | Event | J | R | X (new `damaged/` file) | Row `journal_seq` | Crash here: next claimant does |
|---|---|---|---|---|---|---|
| 0 | start | J* | - | - | V | rebase again |
| 1a | `create_new(R)`, writing | J* | partial | - | V | remove `R` (a) |
| 1b | fsync file, `journal/` | J* | complete | - | V | remove `R` (a) |
| 2 | database tx (CAS) | J* | complete | - | N | remove `R`, rebuild same bytes (b) |
| 3a | `link(J*, X)` | J*, X (1 inode) | complete | X | N | `move_aside` finishes 3b (e) |
| 3b | `remove(J*)` | - | complete | X | N | section 6 rule W-eq installs `R` (c) |
| 3c | sync `journal/`, `damaged/` | - | complete | X | N | same (c) |
| 3d | `link(R, J)` no replace | J' (= R inode) | complete | X | N | `J` and `R` one inode: remove `R` (f) |
| 3e | `remove(R)` | J' | - | X | N | none |
| 3f | sync `journal/` | J' | - | X | N | none |
| 4 | writer returned (holds C) | J' | - | X | N | none |

### 5.2 `.rebase` lifecycle (no journal file, store ahead; there is no `J*`)

| # | Event | J | R | Row | Crash here: next claimant does |
|---|---|---|---|---|---|
| 0 | start | - | - | V | rebuild |
| 1a | `create_new(R)`, writing | - | partial | V | `R` is not W-eq and not equal to the rebuilt file: move to `XR` (bytes kept, outcome `IncompleteRebaseMovedAside`), rebuild |
| 1b | fsync | - | complete | V | if `V == last.seq`: install by W-eq. Else equal to the rebuilt file: remove `R` quietly (W-plan), rebuild |
| 2 | database tx | - | complete | N | W-eq installs `R` (c) |
| 3d | `link(R, J)` | J' | complete | N | remove `R` (f) |
| 3e..4 | as 5.1 | J' | - | N | none |

### 5.3 `done/` name states (checked in C2 and in the closer)

| `J` | `D` | Meaning | Resume | Scan | Close |
|---|---|---|---|---|---|
| present | absent | normal | normal | normal | link, remove |
| present | same regular file | close died between link and remove | continue (game in progress) | finish the close if the row is final | finish: remove `J` |
| present | different file or not a regular file | collision, damage for a person | resume goes on from `J` | `DoneNameCollision`, touch nothing | refuses `AlreadyExists`, touch nothing |
| absent | present | closed | row final: nothing | nothing | idempotent success |
| absent | absent, row final | no journal | nothing | `NoJournalFinal` | |

### 5.4 Locks, for completeness

| `L` | Meaning |
|---|---|
| absent | never claimed; `open(O_CREAT)` creates it, by any claimant, without a race |
| present, unlocked | no writer, no claimant |
| present, locked | a writer or a claimant (indistinguishable to a loser, by design; the message to the user says "in use or being recovered, try again") |

## 6. The complete-`.rebase` test (D4F-R06)

### 6.1 The rule

Applied in C2, and only when **`J` is absent, `R` is present and the row is in progress**. (`J` present: `R` is removed with no test. Row final or no row: `R` is not installed; it goes to `XR`, as B-R05 and the `b_r05` tests have it.)

Let `file` be the `R` bytes, `last` its last record, `V0` the row's `journal_seq` read at C1.

| Order | Clause | Test | Action |
|---|---|---|---|
| 1 | **W-eq** (post-step-2 proof) | `file` scans clean to its end (no torn tail, no damage), its header names this game and this store, `last` ends a rebase (terminal record, or a `Clock` with no running side), **and `last.seq == V0`** | install: `link(R, J)` no replace, `remove(R)`, sync; go on as an intact journal (the usual path applies the plan again, which is idempotent) |
| 2 | **W-plan** (pre-step-2 proof, store-ahead only) | not W-eq, the case is "row has rows or `journal_seq`, no journal" (the store-ahead rebase), and **`file` bytes equal `build_rebased(R = empty, row, rows)`** computed now under `C` | `remove(R)` quietly. Not damage: no `XR`, no `IncompleteRebaseMovedAside`. The rebase that follows writes the identical file. |
| 3 | otherwise | | move to `damaged/<g>.<k>.rebase` (bytes kept, no replace), report `IncompleteRebaseMovedAside`, rebuild from the store |

The old witness was `last.seq >= V0`. It is replaced by equality plus the byte-equality clause. Nothing else in `rebase_is_complete` changes (the shape test stays as a sanity check of W-eq).

### 6.2 Why it is sound

**Lemma 1 (when `J` is absent and `R` exists, game in progress).** `R` is created only by step 1. Step 1 starts with `J` absent only in the store-ahead rebase. In a rebase of a damaged journal `J*` exists until 3a, which comes after step 2 (a database commit). So, at a claim, exactly one of three states holds:

- (A) store-ahead rebase, killed during step 1: `R` is a **cut** prefix, row `V`;
- (B) store-ahead rebase, killed after step 1's fsync, before step 2: `R` is **complete**, row `V` (any relation to `N`);
- (C) any rebase, killed after step 2, between 3b and 3d: `R` is **complete**, row `journal_seq = N = last.seq`.

Leftovers of earlier generations cannot appear: C2 removes `R` whenever `J` exists, and every other `R` is created by this lemma's states. `[INF]` from the code, to be checked by the sweep in 7.1.

**Lemma 2.** In a scan-clean file `seq` strictly increases, so a proper record-boundary prefix of the intended file has `last.seq < N`; a byte-cut file does not scan clean.

**W-eq accepts exactly the complete files.** State (C): complete and `last.seq == N == V0`: accepted. State (B): complete; accepted when `V0 == N`, which is correct (a complete file is a complete file); the usual path then applies the plan. State (A): a cut file. A cut at a byte offset is rejected by the clean scan. A cut at a record boundary ends in `Start` or `Move`, because the store-ahead builder writes `Start`, synthesized `Move` records and one closing `Clock`, nothing else (no copied `Clock`, no terminal record, since the intact run is empty), so the shape test rejects it. So no cut file is installed, in all three families:

- *store-ahead* (A, B above): argued here;
- *journal-ahead* (damaged journal, store longer; `R` copies the intact run, then synthesized `Move` records, then `Clock`): `J*` exists until 3a, so `R` has no install test before step 2; after step 2 only state (C) occurs, and `last.seq == N` is exact;
- *Clock-heavy* (the intact run contains stopped `Clock` records, so a cut file can end in one, which is what FIND-D4R-05 feared): same as journal-ahead. A cut copy of such a run cannot coexist with `J` absent, because `J*` is removed only after the file is complete and `N` is committed. The equality `last.seq == N` also rejects it, since a cut copy has `last.seq < N`.

**W-eq does not reject the complete file in state (C), which R06 showed was rejected.** R06's file had `last.seq = 5` and the row `7` because the row still held the old value `V`. That is state (B), and the witness `last.seq >= V0` was wrong there because `V0` is not `N`. In state (C) the row is `N` by construction (step 2 sets `journal_seq` to `rebased.last_seq`, `[OBS rebase.rs, recover.rs]`).

**W-plan is correct for state (B) with `V0 != N`.** The builder is a pure function of its inputs (`[OBS]` doc of `build_rebased`: "Two runs give identical bytes"); under `C` the inputs (row, rows, start) are the ones step 1 used, because nothing changed them (I5). A complete file equals the rebuilt file; a cut file is shorter, so it is never equal. Removing a file equal to the one that will be written next loses nothing and is not damage.

**What is not covered, and costs only richness.** If the row's `journal_seq` was changed by a non-claim writer between a kill in state (C) and the next claim, W-eq fails; W-plan fails because `R` (which holds the old run's records) differs from the store-only rebuild; the file goes to `XR` with its bytes and the game continues on a store-built journal. Nothing acknowledged is lost (the rows hold it), but `Takeback`, `Pause` and similar records of the old run stay in `XR` and `X` only. This needs a kill in a 3b to 3d window and a non-claim database write to the same game; accepted as a stated residual, `ESTIMATE` negligible, not measured.

**Rejected alternative: a footer or closing marker record.** It would make completeness structural, but it changes the journal bytes (a new record kind or trailer): a stored-format change (G3), a new decoder case, and every existing `.rebase` and test fixture changes. Not needed once the claim removes the concurrency. Kept as the option if Brian wants completeness provable from the file alone.

**Rejected alternative: write `R` under a temporary name, then link it to `R`.** Makes `R` complete by construction, but adds a second new on-disk name. Not needed.

## 7. Code changes, seams, tests

### 7.1 Minimal change list (G1 inside `chess-store` unless section 8 says otherwise)

| File | Delete | Add or change |
|---|---|---|
| `journal/claim.rs` (new, ~80 lines) | | `Claim` (owns the open `L`); `Claim::acquire(journal_dir, game) -> Result<Claim, JournalError>` (create dir and file, `lock_with_grace`, `Locked`); `Claim::probe(...) -> LeaseState`; `lock_path`. `lock_with_grace` moves here. |
| `journal/writer.rs` | the journal-inode `try_lock` and grace in `create`; `probe_path` on `J`; the `journal.create.created` seam use | `create` calls `Claim::acquire` first, then `create_new(J)` (an existing `J` under `C` is `WriteFailed{AlreadyExists}`, not `Locked`); `JournalWriter` owns the `Claim` (field declared last, so it drops last); `from_locked` becomes `from_claimed(claim, file, ...)`; `close_final` drops the append handle, then the claim, after its syncs; `probe` calls `Claim::probe`. |
| `journal/rebase.rs` | `try_lock` on `R`; the `AlreadyExists` to `Locked` mapping; `may_move_aside` parameter and the `Locked` returns in `swap`; the early `remove_file(&new)` branches | `write_rebase_file` keeps `create_new` (an invariant check) and returns `WriteFailed{AlreadyExists}` on collision; `RebaseFile` carries an unlocked handle; `swap` and `write_rebase_file` take `&Claim`. |
| `journal/files.rs` | | `rebase_is_complete(bytes, game, store, row_seq: Option<u64>)`: `>=` becomes `==` (W-eq). `settle_rebase_files_at` returns a new `Settled::Unproven` for "J absent, R present, W-eq failed" instead of moving it aside, so the caller (which has the plan) can apply W-plan; the caller then calls the existing aside code. The public `settle_rebase_files` keeps its signature and behaviour (aside on unproven), documented "caller holds the game's claim". `move_aside_damaged`, `finish_close_final`: pub(crate) variants take `&Claim`; public ones unchanged. |
| `journal/recover.rs` | `lock_open` and the identity check; `prepare`'s locking; the `NotFound` arm in `settle_and_read`; `RACE_ATTEMPTS`, the retry loop, every `Ok(None)` return and the `Option` in `recover_game_once`'s result; the "no file" re-check after step 1 in `rebase`; `Holder::File`'s lock semantics (it holds an unlocked append handle) | `recover_game_once` starts with `Claim::acquire`; the claim goes in `Done`; `survey` (C2) replaces `prepare` + `settle_and_read`; W-plan in the store-ahead branch; the `Stale` loop (3 attempts, keeping `C`); `Fate`/outcome mapping unchanged. `startup` drops the claim before the next game. |
| `store/d4.rs`, `repo/apply.rs` | | `apply_reconcile` takes the witness `(status, journal_seq)` and makes the `UPDATE ... WHERE` conditional; zero rows returns an internal `Stale` (not a new public `StoreError` variant). |
| `datadir.rs` | | `locks_dir()` (`journal/locks`, `0700`) in the layout list; `journal_has_content` ignores `locks/` (lock files are not provenance traces, **to be confirmed by Brian**, 8.2). |
| `fault.rs` | `journal.resume.no_file_seen`, `journal.create.created` (moot; owners and registry test D-143 updated) | new seams below |
| `lib.rs`, `journal/mod.rs` | | nothing public added (`Claim` is `pub(crate)`). |

### 7.2 New failpoint seams (names owned by `journal/` per D-143)

| Seam | Where | Used for |
|---|---|---|
| `journal.claim.acquired` | after C0, before C1 | hold the claim, run every loser intent against it |
| `journal.claim.row_read` | after C1, before C2 | stale-row tests (R02 replay, `Stale` loop) |
| `journal.resume.surveyed` | after C2, before C3 | holder paused with `R` examined |
| `journal.close.before_release` | after the close's syncs, before the claim drops | scanner sees `Held`, then sees `done/` |
| existing: `journal.rebase.built`, `journal.rebase.db_committed`, `journal.rebase.old_aside`, `journal.rebase.new_linked`, `journal.rebase.new_in_place`, `journal.close_final.linked` | | holder paused inside each window |

### 7.3 Test plan

**Deterministic (in-process; two opens of `L` exclude each other, so no child process is needed).** Each holder is paused with a `Pause`/`Delay` fault at a seam while a second task runs.

| ID | Test | Count | Expected |
|---|---|---|---|
| T1 | Loser matrix: holder paused at each of 9 seams (4 new + `built`, `db_committed`, `old_aside`, `new_linked`, `new_in_place`) x loser intents {resume, scan, create, probe} (and `close_final` of a different handle) | 9 x 4 = 36 | loser gets `Locked`/`Held`, never `WriteFailed` or `NotFound`; a hash of `journal/` (names, inodes, sizes) before and after the loser's call is equal |
| T2 | D4F-R01 replay: holder paused after step 1; second resumer | 1 | `Locked`; holder finishes; `fstat(writer fd).ino == stat(J).ino`; no `XR` |
| T3 | D4F-R02 replay: holder paused at `row_read`; a non-claim DB write finishes the game; holder continues | 1 | `Stale`, restart at C1, sees a final row, writes nothing; `journal_seq` unchanged (6) |
| T4 | D4F-R03, R05 replay, no seam: two resumers started together | 2,000 rounds | every round `{Ok, Locked}` in either order; zero `WriteFailed`, zero `NotFound`, zero `{Locked, Locked}`, zero `XR` |
| T5 | D4F-R06 sweep: families store-ahead, journal-ahead, Clock-heavy (stopped `Clock` mid-file) x every record-boundary prefix and a byte sweep x row `journal_seq` in {below, equal, above `N`} x `J` {present, absent} | about 3 x 12 x 3 x 2 | W-eq installs exactly the complete file; no cut file is ever installed; W-plan removes a complete-but-not-W-eq store-ahead file without `XR`; every input byte is found afterwards in `J`, `X`, `XR` or the rows |
| T6 | Windows a, b, c, e, f, the 5.2 states, each by a seam kill in-process then a fresh claimant | 9 | per tables 5.1, 5.2 |
| T7 | `done/` matrix of 18 (existing) | 18 | unchanged results |
| T8 | I6 and R-CL by source scan: no `remove_file`, `rename`, `set_len` or `write` on a lock path; every function that moves a game file takes `&Claim` | 1 | passes |
| T9 | Mutants: skip C0; take C after C1; keep a retry loop; drop the CAS; W-eq `>=`; drop W-plan; release `C` before the close syncs; the 14 survivors of the F review (N03, N10, N12, N13, N27, N28, N41, N42 first) | about 25 | all killed except the equivalents already listed |

**Real multi-process rounds** (the existing child-process driver of the review, roles resume/scan/closer/writer; random seam delays 0 to 200 ms; per-round invariants I1 to I6 plus "outcome is `Ok` or `Locked`"; `L` has the same inode and size 0 at the end).

| Race | Processes | Rounds |
|---|---|---|
| resume / resume, no seam | 2 | 1,000 |
| resume / resume, seams | 2 | 300 |
| resume / scan | 2 | 300 |
| resume / resume / scan | 3 | 300 |
| live writer (3 appends) vs 2 resumers + scan | 4 | 300 |
| closer vs resume + scan | 3 | 300 |
| `kill -9` of the holder (by pid, never `pkill -f`) at each of the 6 rebase and close windows, then a fresh claimant | 2 | 100 per window, 600 |
| `SIGSTOP` of a live writer for 2 s, loser resumes | 2 | 30 (loser `Locked` every time; `SIGCONT` then append works) |
| existing `recovery_kill` | | 100 |

Zero violations in N rounds bounds the per-round failure rate below about 3/N at 95% (rule of three: 1,000 rounds gives 0.3%). The deterministic tests are the proof; the rounds are smoke and a check on `flock` behaviour on this APFS volume `[UNV]`.

## 8. Does the redesign change a stored format or a public surface?

**Needs Brian G2/G3: yes (G2). No G3.**

| # | Item | Class | Needs Brian |
|---|---|---|---|
| 8.1 | **New data-directory names:** directory `journal/locks/` and files `journal/locks/<game_uuid>.lock` (empty, `0600`/`0700`). D-83: "new data-dir names are G2". | G2 | **yes** |
| 8.2 | **D-137 trace rule:** `journal/locks/` is classified as benign (not a provenance trace), so a lock file left beside an empty `chess.db` does not make the store `Missing`. Alternative: count it as a trace. Recommendation: benign (it holds no user data). | G2 (amends D-137) | **yes** |
| 8.3 | SDD 3.11.6 text: "`Lease::probe` takes `flock` on the journal" becomes "on the game's lock file"; SDD 3.7.3 and 3.9: the writer holds the claim, not a journal lock; SDD 3.11.3 step 1: "take `flock` on `.rebase`" is dropped, windows a to f unchanged. Records an amendment to D-83 and D-110 (both G2). | G2 | **yes** (with 8.1) |
| 8.4 | Observable outcomes narrowed: a losing claimant always sees `Locked`, never `WriteFailed{NotFound}`; `IncompleteRebaseMovedAside` and `damaged/*.rebase` appear only for a real dead rebase. No new `RecoveryOutcome` or `StoreError` variant. | G1 (inside the crate; contract narrowed, not widened) | no (inform Brian) |
| 8.5 | Journal bytes, record kinds, header | unchanged | no |
| 8.6 | Database: schema, columns, `journal_seq` meaning. Step 2 gains a `WHERE` guard and sets the same value. | unchanged | no |
| 8.7 | Existing file names (`<uuid>.jnl`, `.rebase`, `damaged/<uuid>.<k>.jnl`, `.<k>.rebase`, `done/`) and their meanings | unchanged | no |
| 8.8 | Public Rust API of `chess-store` (`journal::settle_rebase_files`, `move_aside_damaged`, `swap_in_rebased`, `MoveJournal`, `LeaseState`, `JournalWriter`) | signatures unchanged; `Claim` is `pub(crate)` | no (confirm on the diff) |
| 8.9 | Behaviour change for a **held** game: a process that holds a writer now blocks `probe` through `L`, not through `J`. The meaning of `LeaseState::Held` is unchanged. | G1 | no |

If Brian refuses a new name, there is no sound alternative in this design space (table in section 3); the fallback is to accept the present residual risks D4F-R01 and R02 by name, as the F review offered.

**Proposed decision numbers (not assigned, not added to `architecture.md`; the next free number after D-153 was D-154 when I looked):**

- **D-154** (G2): one per-game claim (`journal/locks/<uuid>.lock`), the lock order of 4.1, the writer holds it for life, the journal inode is no longer locked. Amends D-83 (step 1) and D-110 (no `.rebase` lock), SDD 3.11.6.
- **D-155** (G1): the `.rebase` completeness rule W-eq and W-plan (section 6). Amends D-153's B-R05 witness.
- **D-156** (G1): step 2 is a compare-and-swap on `(status, journal_seq)`, with a bounded restart under the held claim.
- **D-157** (G1): a losing claimant always observes `Locked`; an `AlreadyExists` or `NotFound` under the claim is an invariant violation, not a race.

## 9. Risks, open questions, not verified

| ID | Risk or question | Likelihood and impact | Handling |
|---|---|---|---|
| RSK-1 | `flock` behaviour on the target volume: exclusivity within one process across two `open`s, release at `SIGKILL`, inheritance by a child (Stockfish) | Low; a leaked descriptor would keep a game locked after the parent dies | all fds close-on-exec (SDD 3.11.6 `[UNV]` CT-ST-006); real-process kill rounds in 7.3; add a test that a spawned child does not hold `L` |
| RSK-2 | Lock-file accumulation, one per game, never deleted | Low (`ESTIMATE` 10,000 files for a heavy user) | stated; retirement is a later decision (OQ-3) |
| RSK-3 | Wider blast radius of a stuck holder: before, a stopped scanner held only a journal inode, now it holds the whole game claim while it waits for the database (bounded 5 s per wait, 10 s budget) | Low | the budget and `wait_left` already bound it; T1 covers the loser |
| RSK-4 | The writer's `Drop` order. If the append handle outlives the claim, a new holder could rebase the file under an open writer handle | Medium if mis-coded | field order plus an explicit test that kills the writer thread's handle first; mutant "release `C` first" in T9 |
| RSK-5 | A non-claim database write racing a resumer (OQ-1) | Low; covered by the CAS, which makes the loser restart, not corrupt | OQ-1 |
| RSK-6 | The residual of section 6 (row changed by a non-claim writer after a kill in the 3b to 3d window) | Negligible `ESTIMATE` | stated |
| RSK-7 | Test churn: many existing tests simulate "a live writer" by locking the journal file directly; they must hold `L` instead (`tests/journal.rs`, `journal_race.rs`, `recovery_kill.rs`, `d4_fixes_faults.rs`, `hardening.rs`, `crash.rs`, `d4_verify*.rs` use probe or lock) `[OBS grep, not read in full]` | certain, mechanical | one helper `hold_claim(game)` in `tests/common` |

Open questions: **OQ-1** should `abort_game`, `void_unreadable_game` and a live `finalize_game` for a game with no writer try `C`? (Recommendation: yes for the void and abort of a game that has a journal file, in a later round; the CAS is enough for D4.) **OQ-2** is the message for `Locked` still "the game is open elsewhere"? It can now also mean "being recovered"; `chess-app` text, not decided here. **OQ-3** retirement of lock files.

**Not verified (read-only review).** I ran no code and no test. In particular: that `File::try_lock` excludes two opens in one process on this platform `[UNV]`; that no code path outside the files I read calls `lock`, `probe` or moves a journal (grep of `src/` found none, the test directory was not read in full); that Lemma 1 is complete (the sweep T5 is its check); that `apply_reconcile` can take the conditional `WHERE` without changing its other callers (restore, `store/d4.rs` only, by grep); that no consumer outside `chess-store` uses `journal::settle_rebase_files` and friends (grep found only tests); the cost and the behaviour of 10,000 lock files; any Intel Mac behaviour. I did not look at `chess-app` or the SDD of `chess-app` for how it reports `Locked`.

## 10. Not analyzed

The app layer's use of the outcomes; D-78 seed after a rebase; backup collection and restore (they must take `C` when written, rule R-CL, but they are not in the code yet); network or non-APFS volumes; performance of the claim (one `open` and one `flock` per game per resume or scan, expected microseconds `ESTIMATE`, not measured).
