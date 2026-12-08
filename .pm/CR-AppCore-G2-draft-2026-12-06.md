# CR-AppCore-G2 v0.2 — public Core lifecycle and protocol Part A

**Status:** BASELINED B23 (local). Brian approved v0.2 on 2026-12-06 America/Chicago. The first authorized task is the read-only `.204.1` spike; implementation remains blocked until `.204.18` ownership/mapping decision.  
**Change request:** `chess-a0r.3.204`  
**Baseline:** B23, modifying B22; B22 and `baseline-b22` are preserved.  
**G1:** Brian passed `.190.5` on 2026-12-06 with the package's SA liveness condition. `.159` remains open; no finite shutdown bound is claimed.  
**Changes since v0.1:** G1 pass recorded; added exact B20 task mapping and a human ownership/mapping gate after the read-only spike.  
**Entry to implementation:** local B23 is approved; run the read-only diagnostic spike `.204.1`, then obtain the human ownership/mapping decision `.204.18` before any code task starts.

## Why a focused CR is still needed

G1 approved a private shutdown and test slice. The remaining work changes the public `Core` surface, production startup/recovery wiring, `FrontEndSession` and protocol Part A, and global `ServerStopping` behavior. Those changes cross crate and frontend contracts, so the G1 authorization does not cover them. This is one CR for the related Core/Part A implementation bundle, not one CR per engineering task. Other approved-but-stale work (for example `.3.137.2.1` and `.3.165.4.1`) remains outside this B23 proposal and cannot be dispatched with B19 metadata; any future resumption should batch related work in a later CR rather than create a CR per task.

## Proposed scope

- Implement public Core startup, recovery and shutdown wiring, honoring the factory-owned engine shutdown handle already approved and recorded in SDD §11.10.3.
- Implement the necessary Part A protocol types, dispatcher and `FrontEndSession` routing for commands, queries and subscriptions.
- Publish `ServerStopping` through the global stream according to IFP-APP-02 and IFP-APP-05.
- Implement the approved recovery-success / later-start-failure close-and-reopen behavior and preserve the atomic initial roster from `.3.184`.
- Restore the normal `chess-app` build under the existing warning policy; diagnose the current 110 `dead_code` diagnostics without `allow` attributes or broadening visibility beyond the accepted interface.

## Exclusions

Part B (`.3.13`), `.3.14b`, TypeScript generation and wire frames, Store format/API changes, new dependencies without a reviewed need, unrelated Phase 3 carry-forward issues, and reimplementation of closed `.3.184`. Existing accepted design findings `.3.172`–`.3.175` and `.3.187` remain design authority; they do not mean implementation has passed review.

## Baseline reconciliation

| Existing item | Current state | Proposed B23 treatment |
|---|---|---|
| `.3.12.6` | B20, `in_progress`, assigned SWE; no lease/heartbeat recorded | Supersede with `.204.2`–`.204.7` and `.204.13`, only after the human ownership/mapping decision `.204.18`. |
| `.3.182` | B20, `in_progress`, assigned SWE; no lease/heartbeat recorded | Supersede with `.204.8`–`.204.12`, only after `.204.18`. |
| `.3.183` | B20, open; recovery-success/start-failure behavior | Supersede with `.204.6` after `.204.18`. |
| `.3.12.11` | B20 Major build finding, open | Carry as an affected finding; close only from `.204.13` evidence that the normal package build and relevant tests meet its acceptance criteria. |
| `.3.172`–`.3.175` | B20 approved design decisions/findings; implementation not accepted | Keep open until the mapped `.204.2`–`.204.13` evidence satisfies each finding; close only with traceable evidence. |
| `.3.184`, `.3.187`, `.3.181` | Closed | Preserve as accepted implementation/design inputs; do not reopen or duplicate. |

The assignee record on `.3.12.6`/`.3.182` is not proof that work is abandoned, and the empty live-agent inventory does not establish ownership. The new human decision `.204.18` follows the read-only spike `.204.1` and blocks all engineering implementation tasks. No old status or assignee is changed before Brian decides. B22 remains an immutable snapshot.

### Proposed B23 issue set

On approval, B23 stamps the CR `.204`, its deferred children `.204.1`–`.204.18`, and the affected legacy issues `.3.12.6`, `.3.182`, `.3.183`, `.3.12.11`, and `.3.172`–`.3.175`. The old in-progress records remain untouched at baseline time; implementation is blocked by `.204.18`. After the diagnostic spike, Brian confirms whether the stale assignments are inactive and approves the exact supersession/status mapping. If Brian confirms work is still active, no supersession or duplicate dispatch occurs; the work is handed off or the plan is revised before implementation.

`.3.12.11` and `.3.172`–`.3.175` remain open until their individual acceptance criteria are proven. `.3.141` (Critical) and `.3.159` (Major) remain open, outside scope, and block Phase 3 exit as currently traced; this G2 CR does not accept either risk or close them. `.3.180` is closed under the G1 pass and is not reopened.

## Proposed work sequence and low-confidence estimates

These are planning ranges, not commitments. SWE supplied the implementation split; they exclude elapsed human review time. The first spike is the existing deferred child `.204.1`.

| Bead | Work package | Owner | Estimate |
|---|---|---|---:|
| `.204.1` | Map current build diagnostics to lifecycle, Part A, Part B and unrelated code; verify EngineFactory/FakeEngine and diagnostics prerequisites | SWE | 1–2 h |
| `.204.18` | After the read-only spike, Brian decides stale B20 ownership and approves the exact legacy-to-B23 mapping | Brian | decision time |
| `.204.2` | Verify/implement EngineFactory and test-support conformance before exposing accepted seams | SWE | 2–4 h |
| `.204.3` | Implement public Core types, errors and narrow exports from accepted interface table | SWE | 2–4 h |
| `.204.4` | Implement startup diagnostic logging required by DD-APP-16 (`diag.rs` is currently absent) | SWE | 2–4 h |
| `.204.5` | Wire production Core startup, recovery, roster and Store ownership | SWE | 3–4 h |
| `.204.6` | Implement recovery-success followed by startup failure close/reopen behavior | SWE | 3–4 h |
| `.204.7` | Implement injected Core shutdown handle and ordered session/worker/engine/Store shutdown | SWE | 2–4 h |
| `.204.8` | Implement protocol Part A types and command catalog | SWE | 3–4 h |
| `.204.9` | Route Part A setup commands through the dispatcher | SWE | 3–4 h |
| `.204.10` | Route recovery and game commands through the dispatcher | SWE | 3–4 h |
| `.204.11` | Implement Part A queries and game/global subscriptions | SWE | 3–4 h |
| `.204.12` | Implement global `ServerStopping` publication; vet `EventStream` dependencies before any dependency change | SWE | 2–4 h |
| `.204.13` | Integration acceptance and supported-profile build/test evidence | SWE | 3–4 h |
| `.204.14` | Fresh independent code review of the exact implementation diff | SWE reviewer | 2–3 h |
| `.204.15` | Fresh SA G2 review against accepted SDD and interface boundaries | SA | 1–2 h |
| `.204.16` | Process/traceability check and human review package | PM | 1–2 h |
| `.204.17` | Human G2 pass/return gate | Brian | decision time |

Directional implementation subtotal is **32–50 hours including the spike** (the Beads point estimates use midpoints, 39 hours), with reviewer and PM preparation adding an estimated **4–7 hours**. Human decisions `.204.18` and `.204.17` are not effort estimates. Confidence is low until the diagnostic spike and reachability build; avoid treating this as a schedule commitment.

**Critical path:** `.204.1` (spike) → `.204.18` (human decision/wait) → SWE implementation `.204.2`–`.204.13` (serial work; `.204.10` explicitly follows `.204.9` because both edit the dispatcher) → `.204.14` independent SWE review → `.204.15` SA review → `.204.16` PM package → `.204.17` human G2 gate. Estimated agent effort on this path is **36–57 hours** before contingency, with **44.5 hours** at task midpoints. Human decision latency is excluded.

**Contingency:** 20% (**7–11 hours**, rounded) for spike-discovered reachability, the current dead-code failures, possible EventStream dependency vetting, and integration rework. Planning range including contingency is approximately **43–68 agent hours**, plus human gate wait; all estimates remain low confidence.

## Acceptance evidence

- Current build diagnostics are mapped and the agreed in-scope build is clean without lint caps, new `allow` attributes or unjustified public widening.
- Verify UT-APP-52/53/54 and CT-APP-39, plus the B22 shutdown regressions through the accepted public boundary.
- Verify both production and `test-support` build/test profiles and both engine factory contract paths.
- Verify startup failure cleanup, recovery-then-start-failure close/reopen, initial roster atomicity, command/query routing, subscriptions and `ServerStopping` semantics.
- Independent SWE review and fresh SA G2 review have no unresolved blocking findings; PM records process compliance, trace links and the remaining residual risks.
- The mapped legacy task statuses and findings are reconciled exactly as approved at `.204.18`; `.3.12.11` and `.3.172`–`.3.175` close only with evidence.
- Brian explicitly passes the resulting human G2 package before the gate is resolved or dependent implementation proceeds.

## Risks and open questions

- The current `--features test-support` check reports 110 `dead_code` errors; the prior 99-error inventory used a different revision/profile and is not directly comparable.
- `FakeEngine` factory conformance is an existing G1 condition to verify before exposing seams.
- `diag.rs` is absent though DD-APP-16 calls for startup diagnostics.
- Any `EventStream` dependency must be justified from the accepted contract and independently reviewed before changing Cargo dependencies.
- `.3.159` (stalled writer may hold shutdown open) and `.3.141` (engine-time assumptions) remain open findings; this CR does not accept or close them.

## Approval and execution boundary

Brian approved CR-AppCore-G2 v0.2 for a local B23 baseline on 2026-12-06 America/Chicago. The approved scope is the exact issue set listed above. This authorizes the read-only diagnostic spike `.204.1`; it does not authorize implementation before the human ownership/mapping decision `.204.18`. `.3.159` remains open with no finite shutdown-bound claim, and `.3.141` remains open/out of scope. No remote Dolt sync, Git commit, or Git push is authorized by this approval.

The local B23 pointer and snapshot are recorded in `.pm/B23-baseline-record-2026-12-06.md` and `.pm/baseline-b23.jsonl`. Changes to this plan now require a new change request.
