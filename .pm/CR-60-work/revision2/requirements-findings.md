# CR-60 requirements follow-up

**Revision 2 draft · 2026-12-06 · Systems engineer, Engineer stance**  
**Tracker** chess-a0r.3.188.5 and chess-a0r.3.188.4  
**Source** Git `ac10bb6`  
**Review state** Draft for independent review and disposition

The [patch](requirements.patch) consolidates two sets of dated notes. The original wording is reproduced verbatim in the appended change-log excerpts.

| Entry | Proposed disposition | Source and trace |
|---|---|---|
| IF-4 engine pin | State the accepted Stockfish 19 pin and the separate confirmations of the archive SHA-256 and source tag commit. The build-time check remains the archive checksum. Move the original CR-3 change and CR-18/21 chronology to the change log. | CR-3, CR-18, CR-21, TBD-26, architecture D-9, engine task chess-a0r.3.3 and [fetch evidence §8](../../../docs/engineering/stockfish19-fetch-results.md#8-pin-section-applied-2026-11-09). |
| IF-4 verification and licence | Replace the dated “not verified” statement and the tentative licence compatibility statement with the recorded release-asset facts. Keep the bundled-binary packaging check due and retain TBC-11 open for release, including the embedded NNUE licence question. | CR-18 closes TBC-7, TBC-8 and TBC-9 as to fact. CR-21 and CR-25 retain TBC-11 with Brian as decision owner. [Requirements Decision Log](../../../docs/requirements-changelog.md#decision-log). |
| PLAT-1 invocation | Archive the original web invocation wording and its dated Q75 amendment. The existing invocation line already gives both ways to open the page and the server-running condition. | Q75, PLAT-4, architecture D-8 and the [baseline change history](../../../docs/requirements-changelog.md#change-history). |
| PLAT-1 packaging and PLAT-2 platform verification | Keep the ad-hoc signing clarification and the unavailable-hardware verification rule in place. Both govern current behavior or reporting. | CR-4, UG-4, CR-7.6, FIND-015. |

## Checks and open items

- Confirmed all 86 requirement headings keep their order. The IF-4 and PLAT-1 statements and verification blocks remain byte-identical. TBD-26, TBC-7 to TBC-9, TBC-11 and TBR-6/7 rows remain byte-identical.
- Confirmed the existing change log is an exact prefix of the draft change log. The old inline blocks are present verbatim. Checked both pairs of local cross-links and the fetch-evidence link.
- Ran `git apply --check --whitespace=error`. Product and packaging verification were outside this draft check.
- No new requirement decision is proposed. Independent review and authorization to apply the patch remain pending. Other inline notes, CR-58 timing and allocation, and B21 remain open under their existing records.

## Independent review, 2026-12-06

Recommend adopting this draft for the two scoped entries. CR-18 records the archive checksum confirmation and the release asset evidence. CR-21 records the confirmed tag commit and leaves TBC-11 open for release. The fetch evidence describes the tag commit as provenance and the archive checksum as the enforced check. The PLAT-1 invocation rule still covers both `chess serve` and opening the URL while the server is running. The packaging and unavailable-hardware verification rules remain in the requirements.

Applied both revision 2 patches together in a temporary copy with `git apply --whitespace=error`. All 86 requirement headings, both scoped statements and verification blocks, PLAT-2, seven register rows, and four new cross-links passed the independent comparison. The archived lines match the original, and the original change log remains an exact prefix. Product and packaging verification were outside this review. Application to the live requirements still needs Brian’s decision.
