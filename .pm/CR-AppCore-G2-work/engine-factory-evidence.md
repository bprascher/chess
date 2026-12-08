# B23 `.204.2` — EngineFactory and test-support evidence

**Status:** Engineer implementation complete; independent SWE review remains `.204.14`.
**Baseline:** B23, local only.
**Task:** `chess-a0r.3.204.2` — Verify EngineFactory and test-support conformance.

## [Engineer] Change record

### CHG-116 — Conform App Engine factories to accepted SDD

- **Driver:** B23 task `.204.2`; SDD-chess-app §§11.10.2–11.10.3; D-121.
- **Components/interfaces:** One existing `chess-app` component. No external component interface, dependency edge, stored format, or `chess-engine` API changed.
- **Gate classification:** Q1 no, Q2 no external contract, Q3 no, Q4 no, Q5 no, Q6 no, Q7 no; Q9 yes (internal engine selection and shutdown behavior) → **G1**. Existing SA desk review at `.3.181` accepted this G1 direction with conditions recorded in SDD §11.10.2; Brian's G1 review `.3.190.5` is closed PASS WITH CONDITION. B23 separately authorizes this task. This entry records those approvals and does not approve the later G2 gate.
- **Design:** `seams.rs` defines crate-private `AppEngine::{Real, Fake}`; `Fake` is compiled only with `test-support`. `EngineFactory` methods are synchronous and have no associated type or async trait method. `AppEngine::version` owns the real handshake/fixed fake-name behavior. `EngineShutdownHandle` is app-owned and awaitable; the production factory captures a clone of the same `EnginePool` (shared pool state), and test factories provide an equivalent handle. Core awaits the returned handle after worker/session shutdown and before Store release. No public API or lint suppression was added.
- **G1 conditions preserved:** Only the two approved engine variants exist; no change to `chess-engine`; tests formerly using a custom engine now exercise the existing `FakeEngine` scripted-result and Hang behaviors. Their assertions still cover request parameters, scores by ply, background priority, cancellation/no partial row, and subsequent recovery.
- **Rollback:** Revert this task's scoped source changes before any release; no data migration or persistent format is involved.

### Implementation mapping

| Acceptance criterion | Evidence |
|---|---|
| Production and FakeEngine factories conform to accepted contract | `gateway.rs` returns `AppEngine::Real` for `EnginePool` and `AppEngine::Fake` for the test factory. `EngineFactory` has no associated type, generic method, or async method. The object-safety test constructs `Arc<dyn EngineFactory>`. |
| Normal and test-support profile evidence is recorded | Profile checks and the supported test command are listed below. Both `cargo check` profiles still stop on the known `dead_code` warnings-as-errors set; no warning cap or suppression was added. |
| Public surface matches SDD with no broad visibility or lint suppressions | `seams` is a private crate module; `AppEngine`, `EngineFactory`, and shutdown handle remain crate-private. No new dependency, `allow`/`expect`, or `pub` widening. |

## [RAN] Validation

Pre-change diagnostic baseline is recorded by `.pm/CR-AppCore-G2-work/estimate-spike.md` and its durable output `.pm/CR-AppCore-G2-work/evidence/cargo-check-output.txt`: normal and test-support `cargo check` each exited 101 with 110 `dead_code` diagnostics on the then-current dirty tree.

The durable baseline output and current captured logs (`/private/tmp/chess-app-normal-after.log`, `/private/tmp/chess-app-test-support-after.log`) were compared by diagnostic title and source path. Both profiles have the same set: four additions in `seams.rs` (`EngineShutdownHandle` never constructed; `EngineShutdownHandle::new` never used; `AppEngine` never used; `AppEngine::version` never used) and one removal (`core.rs`: the obsolete `CoreEngine` trait never used), for a net increase of three diagnostics. The four added diagnostics arise from this task and are temporary reachability warnings: the private factory/seams are not yet connected to the public Core entry points scheduled in `.204.3`–`.204.13`. They cannot be removed inside `.204.2` without exposing internal types broadly or suppressing lints, which would violate the accepted scope. Recheck at `.204.13`; the integration build must resolve the seam reachability without a suppression.

Post-change commands:

| Command | Result |
|---|---|
| `cargo check --offline -p chess-app` | Exit 101; 113 `dead_code` diagnostics under the existing warnings-as-errors policy. The package still has not reached its planned public Core integration; the diagnostic delta is analyzed above and no broad visibility or warning suppression was used. |
| `cargo check --offline -p chess-app --features test-support` | Exit 101; 113 `dead_code` diagnostics under the existing warnings-as-errors policy. |
| `cargo test --offline -p chess-app --features test-support --lib --no-fail-fast` | **115 passed, 0 failed, 0 ignored.** Includes Core shutdown order, worker lifecycle/cancellation, real-pool integration, FakeEngine paths, and `gateway::tests::engine_factory_is_object_safe_and_fake_version_is_fixed`. |
| `cargo fmt --check` | Exit 0. |

The ordinary `cargo test --offline -p chess-app --lib --no-fail-fast` profile is not supported by the current workspace: `chess-engine::FakeEngine` is feature-gated and existing `session`/`setup` tests import it without enabling `test-support`. The supported App unit-test profile above enables the feature.

## [Reviewer]

Independent review is assigned to `.204.14`; no self-review or approval is claimed here. The later SA review and human final G2 gate `.204.15` and `.204.17` remain pending.

## Not run / not analyzed / assumptions

- The post-change normal and `test-support` package checks do not pass yet; the package-wide `dead_code` integration work is scheduled across `.204.3`–`.204.13`. The current checks report 113 diagnostics versus 110 at the pre-task spike; this is a visible temporary build regression until the planned Core and protocol integration makes these internal symbols reachable. It must be reevaluated at `.204.13`, without suppressions.
- The standalone `chess-engine` AN-EN-04 contract suite was not separately rerun in this task. The App harness did exercise `AppEngine` through FakeEngine tests and the real-pool worker integration.
- No release, commit, push, or remote Beads sync was performed.
