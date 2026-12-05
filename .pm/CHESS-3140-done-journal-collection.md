# chess-a0r.3.140: may a done journal be collected after a `Failed` recovery outcome?

System architect, 2026-12-03. Desk assessment from reading only; nothing run, no code or baselined document edited, nothing approved.
Tags: [OBS] read, [INF] inferred, [UNV] unverified.

## Answer

**Yes. Collection is permitted and should stay so.** The guard is what the newest verified backup holds, not how startup recovery ended.

## Why

- SDD 3.11.8 and architecture 7.6 (Lifecycle) give the backup as the only condition [OBS].
- `collect_done_journals` deletes a `done/` file only if its last record is terminal and the backup holds the game as final with the same `journal_seq` [OBS `backup.rs`]. A new backup is `quick_check`ed and its file and directory synced before use [OBS `copy_and_verify`].
- It removes only the `done/` name. A name still in `journal/` is untouched [OBS].
- The test case (`journal/` sync fails after the old name is removed). If a power loss undid that removal, `journal/<uuid>.jnl` would return for a game that is final in the database. The next start classes it `FinalClosable`, moves it to `done/` again, and it is collected later [OBS code path; INF as a whole; power loss UNV]. A restore from that backup skips it (final, same `journal_seq`, architecture 7.6 Restore step 3) [OBS text].
- Other `Failed` cases: if finalize did not commit, the backup does not hold the game as final, so the journal is kept. If the close failed part way, either nothing is in `done/` or the `journal/` name remains [INF].

Residual risk: a failed directory sync may point to a bad disk, and the backup is on the same disk. Collection then leaves one copy fewer. The database and the verified backup still hold the game. Accepted by this assessment as no different from any other collection [INF].

## Options

| Option | Effect | Gate | Verdict |
|---|---|---|---|
| A. Permit; add one sentence to SDD 3.11.8 | No behaviour change | G0 text, entered as a dated amendment with RELEASE_NOTES (and Decision Log) entry | **Recommended** |
| B. Skip collection for games with a `Failed` outcome in this open | Weak: at the next open the game may have no journal in `journal/`, so no outcome, and the young backup still allows collection [INF] | G1 (inside `chess-store`) plus SDD text | No |
| C. Remember the failed sync and keep the journal until a later sync of `journal/` succeeds | Closes the gap in B; adds state and tests to protect a duplicate copy | G1 if in memory; G3 if recorded on disk | No |

Proposed text for A (not applied):

> *Collection does not depend on the startup recovery outcome.* A done journal that meets the rule above may be deleted in the same `open` that reported `Failed` for its game, including after a failed directory sync. If a removed name in `journal/` returns after a power loss, the next scan closes it again.

## Adjacent finding (separate from this question)

[INF from OBS, not run] SDD 3.10.1 says a **different** file already in `done/` "is retained alongside the live file and reported as `DoneNameCollision`". `collect_done_journals` does not look for a same-named file in `journal/` [OBS]. So if the game is final and the `done/` file's last sequence matches the backup, the same `open` could delete that file. This needs two distinct files for one game, which is a damage case. Recommend a minor bug bead: first a test that reproduces it; then skip collection when `journal/` holds a different file of the same name (G1). The sentence in option A does not cover this case.

## Question for Brian

None is required: the acceptance criteria let the architect state the intent. If you want to overrule it, the question is:

"When startup reports that it could not finish tidying a finished game's journal, may the app still delete the spare copy of that journal, given that the game is already in the database and in a checked backup?" Recommended: yes.

## Not done

Tests not run; power loss not tested; SDD not edited; the text for A still has to be entered through the change process.
