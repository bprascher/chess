# C5 corrective-record disposition: additional closed issue

**Date:** 2026-12-01  
**Baseline:** B9  
**Issue:** `chess-a0r.3.93`  
**Related deliverable gate:** `chess-t38` / D4R-03 `chess-a0r.3.83`

## Request

Brian: decide whether to accept the new evidence comment on `chess-a0r.3.85` as its corrective record, require a further correction, or leave this C5 recurrence open. D4R-03 acceptance remains held until this Major process finding is dispositioned.

## Evidence

The full process-compliance check found `chess-a0r.3.85` in `closed` status with `close_reason=null`. Its issue description contains the diagnostic test output and the cause split; the resulting work is tracked in `.3.83` (symlink collector fix) and `.3.84` (fixture alignment). A PM comment now points to that evidence and its follow-on issues without changing the original closure event.

The earlier C5 finding `.3.76` covered four legacy gate-helper records and is closed on Brian's Option A disposition. This additional `.3.85` case was not one of those four; the earlier decision is not assumed to cover it. The new Major finding is `.3.93`.

## Options

- **A — Accept the added tracker comment as the corrective record (recommended).** The evidence remains in `.3.85`'s description, the comment links it to the successor work, and the original close event remains untouched. PM can close `.3.93` and return to the D4R-03 acceptance gate.
- **B — Require a different correction.** Keep `.3.93` open and specify what durable evidence or correction is required. D4R-03 remains held.
- **C — Leave C5 open.** Make no further correction now. D4R-03 remains held and Phase 3 is not ready for exit.

**Recommendation:** A, medium confidence. It applies the same evidence-preserving correction accepted for the four earlier records while keeping this newly found case explicit.

## What happens next

If Brian selects A, PM records the disposition and closes `.3.93`, reruns compliance, then returns the D4R-03 deliverable for its separate human acceptance. B or C keeps `.3.93` open and D4R-03 blocked. CR-43/B9 approval and implementation continue independently.
