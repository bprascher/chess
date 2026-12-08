# CR-60 requirements follow-up

**Revision 1 draft · 2026-12-05 · Systems engineer · Engineer stance**  
**Tracker** chess-a0r.3.188.5 and its requirements antecedent chess-a0r.3.188.4  
**Source** Git cdc6cea3235564a693fb4da37a1d70d4c9f56601  
**Review state** Awaiting fresh independent review and disposition. Product verification was not run.

The paired drafts reproduce the intended final docs directory layout. Relative links are written for those destinations. The [patch](requirements.patch) targets only the two controlled requirements documents.

## Findings and evidence

| Finding | Draft action and evidence | Source authority |
|---|---|---|
| CR60-REQ-01, CLI-5 | The [current CLI-5](requirements.md#cli-5-agreed-2026-10-26-q75-headless-run-output-and-exit-status) aligns its opening statement, rule (c) and verification. In independent finding CR60-R1-CLI-01 the opening statement is explicitly conditioned on the ending being saved, as required by the approved CR-58 G3 bullet at original line 1090. Plain-mode EOF suspends the unfinished game. With unsaved logged data, non-terminal plain input or a headless scripted end gives notice and exits 3 after the existing estimated save budget, without a finished-game PGN for an unsaved ending. Terminal EOF or quit gives the applicable notice and exits 0. Existing signal classes and subcommand rules remain. PV-DB-31 stays Not Run. The [historical CLI-5 text](requirements-changelog.md#cli-5-exit-status-history) retains the prior statement and superseded notes and cases. | Original live lines 1078–1092. CR-5, CR-9.13, CR-9.14, CR-19, CR-20, CR-58 and its verification correction. See DAT-53 and DAT-54 and the existing [Decision Log](requirements-changelog.md#decision-log). |
| CR60-REQ-01, DAT-3 | The [current DAT-3](requirements.md#dat-3-agreed-amended-2026-10-26-q41q70q75-per-game-statistics) and its verification group the ECO cases by position, import outcome, interaction, and archive. They preserve deepest named position, ply 0, standard FEN, normalized and malformed tag behavior, mismatch choices, archive handling and notices. ECO lookup is in chess-rules and classification uses it from chess-domain. Independent finding CR60-R1-DAT-01 restores explicit archive pass criteria. Stored ECO fields in games.json are preserved without prompting, and an interactive archive containing ECO only in PGN tags prompts once per mismatch. Choices still travel with the apply request and CancelImport is refused or has no effect. The [prior ECO wording and tests](requirements-changelog.md#dat-3-eco-classification-history) are transcribed. The later time-clause verification stays in place. | Original live lines 542–551. CR-8, CR-9.8, CR-9.11 through CR-9.14 (archive pass criteria at original line 550 and Decision Log line 331) and architecture D-20 as corrected by D-75. The tag-only empty-name and matching-tag named cases also agree with the existing crates/chess-domain/src/eco.rs outcome mapping. |
| CR60-REQ-01, DAT-7 and DAT-8 | Moved the [withdrawn CR-51 text](requirements-changelog.md#dat-7-withdrawn-cr-51-draft) and the [withdrawn CR-49 text](requirements-changelog.md#dat-8-withdrawn-cr-49-wording) without updating historical dates or claims. Live entries point to those blocks. The CR-54 DAT-7 rule and verification, DAT-8 statement and clauses, its latest recorded verification paragraph and risk status stay in the live entries. | Original live lines 583–630. CR-54 withdraws CR-51 and restates CR-49 DAT-8. Decision Log rows dated 2026-12-02 and 2026-12-03 retain approval and status details. |
| CR60-REQ-02, Open Questions | Moved only the two [early confirmation requests](requirements-changelog.md#early-interpretation-confirmation-history) with an operative pointer to CR-6.3. Other questions and register entries are unchanged. | Original live lines 1258–1260 and Decision Log CR-6.3 (FIND-003), which explicitly confirms the CR-4 cases and earlier CR-1, CR-2 and UI-7 interpretations. |

## Dated material retained for disposition

- **DAT-8, 2026-12-03 status.** Retain the V54-04 pass with a chess-a0r.3.132 exception and its original review-status wording until the verification owner maps the later .132 evidence to every affected V54-04 case. The later issue closure alone does not establish V54-04 without exception, V54-03 or the App clause of V54-06.
- **CR-58 dated corrections, DAT-53/54 and PLAT-4.** The five-second language is an estimate governed by TBR-6. The measured points, statistic, margin and limits under TBR-7 remain open. The CR-58 section and both register rows are unchanged. Folding those cases in a future revision must preserve one budget for stop and save and keep its duration provisional until a timing disposition. The fifteen CR-58 unallocated records belong to chess-a0r.3.189.
- **DAT-7 and ASM-SCOPE-1.** The operative CR-54 U1 rule, original-journal obligation and V54-05 evidence state remain distinct from withdrawn CR-51. CR-56 design details and the TBC-12 meaning of “distributed” still need separate dispositions.
- **Other dated markers.** The 99-line initial marker count was heuristic. This revision addresses the four rows above. Other markers still require source review. Examples include IF-4 historical and current wording under CR-18 and CR-21, platform verification limits under PLAT-1 and PLAT-2, and CR-58 corrections outside CLI-5. None was removed or newly dispositioned.

## Draft checks

- All 86 requirement headings retain their order. The preexisting requirements change log, including its entire Decision Log, is an exact prefix of the draft change log.
- The complete CR-58 stage 1 block, TBR-6 and TBR-7 register rows and original DAT-8 verification-status lines match cdc6cea.
- A heuristic scan of local inline Markdown links and reference definitions checked 56 occurrences involving the draft pair as docs directory targets. It found zero missing files or anchors. Prose pointers, external URLs and publication rendering were outside the scan.
- Patch applicability and added whitespace were checked with git apply --check --whitespace=error. No product tests ran and no Beads state or approvals changed.
