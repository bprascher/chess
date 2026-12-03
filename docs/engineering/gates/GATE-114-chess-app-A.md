# GATE-114: chess-app Part A

| Field | Value |
|---|---|
| Gate | GATE-114 |
| Baseline | B8; SDD-chess-app v1.0, including approved GATE-112 alignment CR chess-a0r.3.67 |
| Tier | **G1, pending System Architect desk review.** Q1 no (one crate); Q2 no when the SDD contracts are preserved; Q3 no; Q4 no; Q5 no new stored format; Q6 no concurrency change; Q7 no contradiction intended; Q8 no for this local v1 component; Q9 yes, existing component behavior; Q10 no. Any need to change a cross-crate contract, dependency edge, or stored format stops implementation for change control. |
| Approver | System Architect agent, as a desk review under SWE-001 |
| Status | **PENDING** |
| Scope | `crates/chess-app` Part A under `chess-a0r.3.12`: Core lifecycle, session actors, services, JournalCodec, EngineGateway, and the associated tests. |
| Human gate | Separate from this G1 review: phase G3/deliverable acceptance remains with Brian where required by the phase plan. |

## Change proposal

- **Goal and drivers:** implement the baselined app design for the Core and live game path; address `chess-a0r.3.12` acceptance, including one Fact per journal record kind, crash resume, Strict-mode engine exclusion for a human, unfinished-game slots, `Core::open`/`open_default`, and required coverage.
- **Components/interfaces:** one existing crate. Preserve architecture §3.2 edges and SDD §4.7/§5.7 contracts, including the approved `MoveJournal::open_for_resume` contract in CR chess-a0r.3.67.
- **Options:** (1) implement to SDD v1.0 (selected); (2) defer implementation and leave the app task open. No design alternative is needed while the approved contract is implementable.
- **Risk and rollback:** uncommitted changes remain in the shared working tree and can be revised before acceptance. No data migration, schema, journal-format, or public contract change is authorized here.
- **Evidence:** baseline test `[RAN] cargo test -p chess-app --no-fail-fast` passed with 0 tests; the crate is an empty scaffold at baseline. Exact baseline build/test versions are recorded in the task handoff.
- **Implementation evidence (partial):** `docs/engineering/step-chess-app-A-evidence.md` records the JournalCodec-only implementation, passing checks, measured line coverage, incomplete acceptance criteria, and two cross-crate/API findings. The rest of Part A is not implemented, so the gate is not ready for desk review.
- **Reviewer:** independent System Architect desk review; not performed by the implementer.

## Approval record

Pending G1 desk review after implementation and independent code review. Work is incomplete and two API boundary findings need disposition before the affected scope can continue. No approval is claimed. GATE-114 does not supersede GATE-109 release conditions or human G3 acceptance for one-way stored formats.
