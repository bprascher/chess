# G1 Architecture Review: D4R-03 Symlink Collector

| Field | Value |
|---|---|
| Date | 2026-11-30 |
| Scope | `chess-a0r.3.83`, `collect_done_journals` and the D4R-03 startup regression |
| Review gate | Project G1; architecture risk tier R0 (score 1/21) |
| Evidence | Source/SDD inspection; test execution not verified |

## Engagement profile

```yaml
engagement:
  id: ENG-001
  system: chess-store
  intent: brownfield-extend
  phase: build
  criticality: C4 internal convenience (ASM-001)
  regulatory: [none assumed]
  scale: not applicable to this local file-handling change
  organization: existing chess-store team; shared repository
  constraints_refs: [D4R-03, DD-ST-020 / SDD 3.11.8]
  risk_appetite: low
  time_horizon: existing product lifetime
  decision_authority: project G1 gate owner
  evidence_level: source inspection; runtime evidence pending
  known_landscape: Store::open recovery followed by automatic verified backup
```

`ASM-001`: the store is a local single-user application and this change does not cross a trust or service boundary. Validate against the product deployment profile if the scope expands.

## GATE-001 — risk score

| Factor | Score | Rationale |
|---|---:|---|
| Blast radius | 0 | One internal collector path |
| Reversibility | 0 | Local guard is trivial to revert |
| Novelty | 0 | Standard filesystem metadata check |
| Regulatory or safety | 0 | None identified |
| Cost of change and spend | 0 | Small in-crate change |
| Data sensitivity | 1 | Local game/journal data |
| Cross-team coupling | 0 | No consumer contract changed |
| **Total** | **1/21** | **R0** |

Project G1 is the required engineering review label; it is distinct from this risk-proportional R0 tier. R0 requires an architect self-check; this review additionally records a separate falsification pass due to the explicit G1 assignment.

### [Architect]

The issue is that startup recovery correctly treats a symlink at `journal/done/<uuid>.jnl` as a collision, but the subsequent automatic backup collector could follow it while scanning and remove the symlink entry if the target journal and backed-up terminal row matched. This violates D4R-03’s non-destructive collision behavior.

Options considered:

| Option | Trade-off |
|---|---|
| A. Call `symlink_metadata` and skip entries whose file type is not a regular file (implemented) | Small, explicit no-follow eligibility check; retains existing scan and matching semantics for regular files. A path could theoretically change between metadata and read, though the store directory is locally controlled. |
| B. Open each entry with platform-specific no-follow flags, then inspect the opened handle | Stronger protection against a path replacement race; more platform-specific code and complexity than the present local invariant requires. |

Recommendation: Option A. It directly addresses the observed defect, creates no public API or stored-format change, and leaves the SDD’s verified-backup terminal status/sequence rule intact for ordinary files. Confidence: Medium pending execution evidence.

### [Review Board]

- **Finding FND-001 | Severity: Minor | Lens: Data / correctness.** The SDD §3.11.8 permits deleting a done journal only when a verified backup contains its terminal row and matching `journal_seq`. The new guard is before `scan_file`, so symlinks and other non-regular entries cannot be followed or removed by this collector; regular-file checks remain downstream. The regression exercises `Store::open`, asserts the completed backup row/sequence, and checks the target bytes and symlink remain. This is adequate by inspection. **Required action:** obtain successful targeted regression and regular-file collector test results before closing the implementation issue; currently neither is verified.
- **Finding FND-002 | Severity: Note | Lens: Evolution.** `symlink_metadata` followed by path-based `scan_file` leaves a metadata/read race if an attacker can mutate the private data directory concurrently. No evidence indicates that such an actor is in scope; the project’s data directory is treated as locally controlled. Revisit with no-follow handle-based opening if that trust assumption changes.

## Verdict

**Approve with conditions** for the design and code shape. FND-001 is a verification condition: the targeted D4R-03 regression and existing regular-file terminal-sequence collection test must complete successfully. Their prior attempts launched without producing results and were interrupted; this review did not run them. No test is claimed to pass. FND-002 is recorded as a scope note, not a blocker under ASM-001.

## Guardrail and scope check

- No public API, persistent format, or component ownership change identified.
- Regular journal collection remains gated on a terminal record plus matching terminal DB status and sequence in the verified backup.
- No Mermaid or new architecture component was needed.
- Not analyzed: concurrent hostile mutation of the private data directory; end-to-end performance impact; unrelated App A and recovery-test failures.
- Human sign-off: G1 disposition is required from the designated project gate owner; this review does not claim that approval.
