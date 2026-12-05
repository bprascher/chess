# CR-60 / .3.188.2: read-only outline of docs/architecture.md

Prepared 2026-12-05. Not an audit and not an edit. CR-60 is not approved. Figures come from a script; line numbers are for `main` 2f7d360.

- Size: 833 KB, 3525 lines, 14 Mermaid diagrams.
- Front matter before the second heading: 56 KB.
- Lines that carry dated-note, amendment, addendum or superseded markers: about 355 KB (43% of the file). Rough pattern match.
- Files outside .pm that mention architecture.md: 61.

| Level | Line | KB | Heading |
|---|---|---|---|
| 1 | 1 | 832.9 | Chess Application — Architecture |
| 2 | 159 | 1.9 | 1. Architectural principles |
| 2 | 169 | 12.9 | 2. System context and deployment |
| 2 | 315 | 38.0 | 3. Code organisation |
| 2 | 567 | 43.7 | 4. The shared core (`chess-app`) |
| 2 | 876 | 57.0 | 5. Protocol (front-end ↔ core) |
| 2 | 1138 | 22.8 | 6. Front-ends |
| 2 | 1329 | 76.8 | 7. Persistence |
| 2 | 1726 | 22.5 | 8. Cross-cutting concerns |
| 2 | 1836 | 8.5 | 9. Testing architecture (mapping test-strategy onto this design) |
| 2 | 1869 | 26.2 | 10. Requirements traceability (component view) |
| 2 | 2065 | 420.1 | 11. Decisions |
| 2 | 3410 | 7.1 | 12. Risks |
| 2 | 3435 | 3.9 | 13. Next steps |
| 2 | 3448 | 34.8 | 14. Assumptions and open items |

## Files mentioning architecture.md (count)

- CLAUDE.md:1
- Cargo.toml:1
- README.md:3
- RELEASE_NOTES.md:20
- crates/chess-store/tests/drift_guard.rs:2
- docs/SRR-SFR-readiness.md:2
- docs/architecture.md:20
- docs/design/AMENDMENT-step1-reconciliation.md:6
- docs/design/Board-pass-store-journal.md:22
- docs/design/OQ-16-desk-review-systems-engineer.md:13
- docs/design/OQ-16-limited-rereview-architect.md:2
- docs/design/OQ-16-limited-rereview-systems-engineer.md:6
- docs/design/SDD-G1-desk-review-2026-11-05.md:1
- docs/design/SDD-G1-rereview-2026-11-05.md:5
- docs/design/SDD-architect-triage.md:1
- docs/design/SDD-chess-app.md:6
- docs/design/SDD-chess-cli.md:9
- docs/design/SDD-chess-domain.md:26
- docs/design/SDD-chess-engine.md:5
- docs/design/SDD-chess-rules.md:25
- docs/design/SDD-chess-server.md:15
- docs/design/SDD-chess-store.md:6
- docs/design/SDD-consistency-review.md:3
- docs/design/SDD-desktop-tauri.md:9
- docs/design/SDD-ui.md:7
- docs/design/SDD-v0.2-joint-review.md:11
- docs/design/SDD-v0.3-joint-review.md:14
- docs/design/SDD-v0.4-consistency-pass.md:5
- docs/design/SDD-v0.5-consistency-pass.md:12
- docs/engineering/SWE-001-engagement-profile.md:3
- docs/engineering/app-a-preferences-contract-assessment-2026-12-01.md:2
- docs/engineering/d4-resume-protocol.md:1
- docs/engineering/decision-package-tbd36-cli-surface.md:1
- docs/engineering/dependency-lookup-step1.md:2
- docs/engineering/dependency-lookup-step2.md:1
- docs/engineering/desk-review-G1-step2-D3.md:1
- docs/engineering/gate-briefs-store.md:1
- docs/engineering/gates/GATE-115-chess-domain-c-c-draw.md:1
- docs/engineering/readiness-chess-rules.md:13
- docs/engineering/readiness-step2-3.md:38
- docs/engineering/readiness/READY-chess-app-2026-11-30.md:1
- docs/engineering/review-chess-store-A.md:2
- docs/engineering/review-chess-store-B.md:1
- docs/engineering/review-chess-store-D4.md:1
- docs/engineering/review-chess-store-fixes-2.md:2
- docs/engineering/review-cr59-app-interface.md:1
- docs/engineering/review-latin1-policy-recheck.md:1
- docs/engineering/review-store-zero-db-wal.md:1
- docs/engineering/se-confirmation-policy-readings.md:1
- docs/engineering/step-chess-app-core-lifecycle-evidence.md:1
- docs/engineering/step2-deps-findings-packages.md:1
- docs/engineering/step2-store-A-evidence.md:1
- docs/engineering/store-completion-allocation.md:1
- docs/functional_decomp.md:1
- docs/handoff_se_to_architect.md:5
- docs/requirements.md:9
- docs/test-strategy.md:1
- docs/trade-study-gui-board-refined.md:3
- docs/trade-study-gui-board.md:5
- docs/use_cases/README.md:1
- third_party/eco/SOURCE.md:1
