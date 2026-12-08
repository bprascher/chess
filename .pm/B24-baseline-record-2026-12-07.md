# B24 baseline record — App Core error cause type exports

## Approval and change

Brian approved option 1 on 2026-12-07 (America/Chicago): name and export `StoreUnavailableCause` and `BackupFailureCause` using the variants already specified in SDD §11.10.1; update IFP-APP-06 and `.204.3`; add one SA-owned SDD amendment task. The user response is recorded verbatim on decision `.3.205.1`.

The contract gap was identified by SA review `.pm/CR-AppCore-G2-interface-review-2026-12-07.md`: §11.10.1 specified cause variants but omitted Rust type names, while IFP-APP-06 required an exact root export list. The approved change adds names only and changes no cause variant, consumer behavior, dependency, storage format, or runtime behavior.

## B24 scope

- Modifies B23; prior baseline pointers and snapshots `baseline-b23` / `.pm/baseline-b23.jsonl` and `baseline-b22` / `.pm/baseline-b22.jsonl` remain preserved.
- Restamps the B23 baseline issue set as B24 and adds the B24 CR `.3.205`, human decision `.3.205.1`, SA task `.3.205.2`, plus gate `chess-8zk`. Program `chess-a0r` now records `baseline_current=B24`; Phase 3 and affected issue metadata are stamped B24.
- `.3.204.3` acceptance now explicitly names the cause types and depends on SA task `.3.205.2` to update the SDD first. `.3.204.4` carries forward into B24 with unchanged acceptance and active work.
- B23 App Core lifecycle/protocol scope, estimates and final gates remain. `.3.204.17` is still the human G2 pass/return gate. `.3.141` Critical and `.3.159` Major remain open/out of scope.

## Local baseline mechanics

- Local Dolt commit: `jv7s2r7h`.
- Branch pointer: `baseline-b24`; `baseline-b23` and `baseline-b22` preserved.
- Snapshot: `.pm/baseline-b24.jsonl`, 618 issues (615 in B23 plus the three `.205` issues).
- `bd diff baseline-b24 HEAD` was empty at the baseline checkpoint. Subsequent execution updates (SA task claim and CR parent status) are recorded separately and do not change the approved issue set.
- `bd dep cycles`: none. Targeted `bd lint` on the CR, decision, SA task, and `.204.3`: no warnings.
- Phase autonomy remains `run-to-gate`.
- Added SA task estimate: 30 minutes. Estimate effect: approximately 43.8–69.0 agent hours including the existing 20% contingency, versus B23 rounded 43–68 hours. Path addition is `.205.2` → `.204.3`; other task order and gates are unchanged.
- No remote Dolt sync, Git commit, or Git push.

## Execution and remaining work

- Human decision `.205.1` is closed with Brian’s choice. SA task `.205.2` is now in progress; it owns only `docs/design/SDD-chess-app.md` and `.pm/CR-AppCore-G2-work/cause-types-sdd-amendment-evidence.md`.
- Change-control parent `.205` remains open until the SA amendment evidence is accepted.
- `.204.3` is open but blocked on `.205.2`; no SWE source edits were made before approval. `.204.4` is independently in progress under B24.
- After PM verifies `.205.2`, `.204.3` can resume; the remaining B23 implementation and independent reviews continue toward `.204.17`.
