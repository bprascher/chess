# Review: CR-59 app interface amendments

ID: REV-CR59 | Version 1.0 | 2026-12-05 | Owner: systems-engineer (independent Reviewer stance)

**Scope:** SDD-chess-app §11.10, SDD-chess-store §7.5, the CR-59 notes in `docs/architecture.md`, `docs/requirements.md` and `RELEASE_NOTES.md`, against the comments on `chess-a0r.3.172` to `.175` and `.pm/CORE-public-api-proposal-2026-12-04.md` (§1a, §1c, §2 to §4). Text review only; nothing built or run. This review approves nothing.

**Verdict: Accept with comments.** The four quotes in §11.10 match the tracker. The design content stays within the recorded options; no extra scope found. The `.173` label correction (his "A" answered the question as put; it is option B in the 1c table) is correctly reflected in §11.10. No Critical finding. Close FIND-CR59-01 to -04 before the affected build starts.

| ID | Severity | Rule | Evidence | Impact | Action |
|---|---|---|---|---|---|
| FIND-CR59-01 | Major | Approval traceability | `.175` and `.172` rest on a sentence copied from `.174` that names a different decision. For `.175` the reading "was stated back to him for correction"; no reply is recorded in the comments read | The G2 for a Store API change rests on a recorded reading, not on words naming it | Brian to confirm both readings in his own words; record on the beads |
| FIND-CR59-02 | Major | Complete, unambiguous | §11.10 item 2 reuses `Closed`, which ST-APP-1 reaches only via `ShuttingDown` ("sessions suspended, log flushed"). Not stated: release of store handle, locks and process heartbeat, log flush, the error returned to later commands, whether queries are refused | "Close and reopen" may fail within one process; "refuses the next command" has no expected value | State the teardown and the refusal error; add both to UT-APP-53 |
| FIND-CR59-03 | Major | Verifiable | UT-APP-53 needs a roster insert to fail after recovery, but the Store is not a seam (D-39) and no injection means is named. A restored backup that already has computer Players inserts nothing, so the `RestoreBackup` case needs a backup without them [INF]. It also needs the DD-APP-16 log, which the `.173` comment reports absent; §11.10 omits that deviation, which proposal 1c states | UT-APP-53 may be impossible to run as written | Name the fault means and backup fixture; record the log dependency in §11.10 |
| FIND-CR59-04 | Major | Verifiable | UT-APP-52 expects "its" mapping for each store open failure, but no table maps store errors to `OpenError`, `BlockReason`, `Internal` or `StoreProblem`; types of `cause`, `id`, `version`, `kind` are not given | Pass or fail cannot be decided from the text | Add the mapping table and field types |
| FIND-CR59-05 | Minor | Verifiable | CT-APP-39 ("open together") does not force both cores into the race window, so it can pass by timing | Weak evidence at app level (CT-ST-094 has the same limit at store level) | Add a barrier or a stated repeat count |
| FIND-CR59-06 | Minor | Consistency | §11.10 and the DD-APP-01 note say IFP-APP-01, ST-APP-1 and SEQ-APP-07 are amended, but only DD-APP-01 has a pointer; `state()` still reads "Ready or NeedsRecovery"; `CoreConfig` still shows timeouts; SEQ-APP-07's change is not described. SDD-chess-store roster batch rows (§3.5.4, §3.7.2) have no pointer to §7.5 | A reader of the original text gets the old contract | Add dated pointers; state the SEQ-APP-07 change |
| FIND-CR59-07 | Minor | Completeness | Proposal 1c: remove or justify `#[allow(dead_code)]` on `EnginePurpose` (gateway.rs). Not carried into §11.10 item 4 | May be lost at `.3.14a` | Carry into the `.3.14a` work order |

**Open items:** the `.3.14` split needs a program-manager plan change; proposal 1b (G1) not covered; no async library vetted or added; UT-APP-52, UT-APP-53, CT-APP-39, UT-ST-094, CT-ST-094 Not Run.

**Not checked:** other SDDs and code, whether the new test IDs collide elsewhere, Mermaid, and the chat in which the questions were put to Brian.

## Follow-up check, 2026-12-05: review additions and Q-CR59-1

Software engineer, fresh Reviewer stance. Reading only: SDD-chess-app §11.10 and §11.10.1, SDD-chess-store §7.5 and its pointers, against this review and the comments on `chess-a0r.3.172` to `.175`. This approves nothing.

**Verdict: Accept with comments.** The text added for FIND-CR59-02 to -07 answers each action. The Q-CR59-1 quote matches Brian's words on `.174`, and the `CoreClosed` text stays within option B (closed core, also after `shutdown`; `ShuttingDown` unchanged). The §7.5 pointers sit by the roster rows [OBS]. Nothing was checked against code or compiled.

| ID | Severity | Finding | Action |
|---|---|---|---|
| FIND-CR59-08 | Minor | §11.10.1 says `CoreClosed` "is added to §6", but the §6 catalogue has no row or dated pointer for it | Add the row or pointer |
| FIND-CR59-09 | Minor | Brian's later confirmations of the `.175` reading (`.175` comment, "confirm my .3.175 answer as stated") and the `.172` reading (reply "A") are not in the documents: §11.10 and store §7.5 still show them as only stated back, and RELEASE_NOTES says FIND-CR59-01 is with Brian | Add a dated note |
| FIND-CR59-10 | Information | The SDD-chess-app CR-59 revision row does not mention §11.10.1, `CoreClosed` or UT-APP-54 | Extend or add a row |
