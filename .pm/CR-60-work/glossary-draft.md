# Chess project glossary

**Draft 0.2 · 2026-12-06 · Systems engineering · B21 · chess-a0r.3.188.3**

This glossary explains the terms used in the architecture description and its diagrams. It uses the current requirements, accepted decisions and component designs as sources. The architecture references describe where the terms are used. This is an engineering draft, not an independent review or acceptance record. Coverage is indexed below by architecture heading and diagram. Source links point to the documents inspected for meaning.

## Chess, Players and game states

| Term | Definition and project context | Source |
|---|---|---|
| Abort | A confirmed early end requested by the watcher of a computer–computer game. It has no result, rating or win/loss/draw effect. | [Game states][A43], [game flow][Rgame] |
| Active Player, active profile | The registered human selected in a front-end session. This Player is the source of its preferences and may be the watcher of a computer game. | [Players][Rply], [App definitions][Dapp] |
| Archive a Player | Hide a Player from normal selection while keeping their identity and history. A full-data archive is a different use of the word. | [Players][Rply], [persistence][A72] |
| Awaiting move | Live state in which the side to move can make a legal move, subject to game policy. | [Game states][A43] |
| Castling | A legal move of the king and rook made together under castling conditions. The standard UCI move records the king's two-square move. | [Chess rules][Rrule], [Rules definitions][Drules] |
| Category, class, class band | A named strength range. A human self-assesses their starting category. A computer's creation class sets its fixed engine parameters, while its displayed category follows its current Strict Elo. | [Players][Rply], [computer Players][A46] |
| Check and checkmate, mate | Check threatens a king. Checkmate means the checked side has no legal reply and loses. A mate evaluation is an engine score about a forced mate. | [Chess rules][Rrule], [analysis][Rana] |
| Clock specification, time control, increment | The game clock's base time and per-move increment, written as base+increment where applicable. Time controls are optional in Strict, and Training is untimed. | [Chess rules][Rrule], [game states][A43] |
| Computer Player, computer roster | A persistent Player controlled by Stockfish, with identity, engine parameters and two ratings. The roster is the collection of generated computer Players. | [Players][Rply], [computer Players][A46] |
| Completed and finalized | Completed describes a game that reached a result. Finalized describes the Store transaction that persists the ending and its applicable effects. CR-58 requires the result to be shown once saved. | [Game states][A43], [CR-58][R58], [ownership][A74] |
| Custom start, standard start | A game may begin at a supplied position. A position equal to the standard initial FEN in all six fields counts as standard, including during import and hashing. | [Chess rules][Rrule], [data model][A72], [decisions][A11] |
| Dead position, insufficient material | A dead position is one in which neither side can checkmate by any legal sequence. The project detects this draw through insufficient material only. | [Chess rules][Rrule] |
| Draw, draw offer, draw declined | A drawn game has result ½–½. A draw offer is a policy-governed request, distinct from an automatic rule-based draw. Clocks stop while an offer is pending under the game-state rules. | [Chess rules][Rrule], [game states][A43], [mode policy][A44] |
| ECO, opening classification | **Encyclopaedia of Chess Openings** code. The bundled Lichess table identifies the deepest named position reached, and imported tags follow DAT-3 mismatch rules. | [Per-game statistics][Rdata], [interfaces][A57] |
| Elo, Elo track / scale, K-factor | The rating system named after Arpad Elo. Each Player has separate Training and Strict tracks. K is the multiplier on a rating update, with a separate rated-game count per track. | [Ratings][Relo], [computer Players][A46] |
| En passant | A pawn captures a pawn that has just advanced two squares as if it had advanced one, when the legal conditions are met. The relevant target is represented in FEN or the position key under the rules for that format. | [Chess rules][Rrule], [Rules definitions][Drules] |
| Engine thinking and engine error | Game states for a computer search in progress or a failure such as a crash or timeout. The clock rule for engine failure comes from ENG-4 and the game-state model. | [Game states][A43], [engine requirements][Reng] |
| EPD, EPD key | **Extended Position Description**. The ECO lookup key uses the placement, side to move, castling rights and legal en-passant target fields. | [Rules definitions][Drules], [decisions D-20 and D-75][A11] |
| FEN | **Forsyth–Edwards Notation**. Six-field description of a position, accepted for new-game starts and position analysis under GAME-1, RULE-8 and IF-3. | [Chess rules][Rrule], [interfaces][Rif], [RULE-8 and IF-3][Rrule] |
| FIDE | **Fédération Internationale des Échecs**, the International Chess Federation. Its Laws of Chess are the RULE-1 reference, subject to the project's stated deviations. | [Chess rules][Rrule] |
| Fifty-move rule | Draw condition after 50 moves per side without a pawn move or capture. This Game applies it automatically, with checkmate taking precedence on the triggering move. | [Chess rules][Rrule] |
| Fischer increment | Time added to the mover's clock after a move under the applicable time-control rules. | [Chess rules][Rrule], [mode policy][A44] |
| Flag fall | Time runs out for a side. The opponent wins unless they cannot checkmate by any legal sequence, in which case the result is a draw. Evaluation flag has a separate meaning. | [Chess rules][Rrule], [game states][A43] |
| Game history, PGN review | Saved games and their move records as seen in history. A reviewed/imported position or game is distinct from a live session. | [Game flow][Rgame], [analysis][Rana], [interfaces][Rif] |
| Game-ending action, ending, result, termination reason | An action or rule that ends play. The result is the score, where applicable. The termination reason records how play ended, for example checkmate, resignation or voided by reset. | [Game states][A43], [data model][A72], [CR-58][R58] |
| h–h, h–c, c–c | **Human–human**, **human–computer**, **computer–computer** matchups. Stored enum spellings include `hh`, `hc` and `cc`. | [Domain definitions][Ddomain], [data model][A72] |
| Held game, held session | A suspended game opened to resign or abort from the resume prompt. The domain game remains suspended during this operation. | [App definitions][Dapp], [journal][A76] |
| Hot-seat | Two human sides use one local play interface. Applicable action prompts can ask which side is acting. | [Game flow][Rgame], [game states][A43] |
| In progress, unfinished, unfinished slot | An unfinished game retains its per-mode slot claim for each applicable Player, including when suspended. A computer holds a slot only in c–c. CR-58 includes an ending that is still awaiting save within the restriction. | [Game flow][Rgame], [CR-58][R58], [data model][A72] |
| Matchup, mode | Matchup is the combination of human and computer sides. Mode is the selected Training or Strict ruleset for the game. | [Players][Rply], [mode policy][A44] |
| Move now | The `CancelEngine` action for an allowed human–computer play search. It uses the best available move from the cancelled search under the engine contract. | [Engine requirements][Reng], [mode policy][A44] |
| Move list, main line | The ordered moves of the actual game, accounting for accepted takebacks. Alternative lines are variations. | [Chess rules][Rrule], [analysis][Rana] |
| NAG | **Numeric Annotation Glyph**. A PGN annotation encoded with a dollar sign and a number, preserved with comments and variations as specified for import and export. | [Interfaces][A57], [file interfaces][Rif] |
| Paused, step, delay | Watcher controls for c–c. Pause stops play and freezes clocks, Step advances one move, and delay paces watched moves. Suspension is the separate persisted interruption state. | [Game flow][Rgame], [game states][A43] |
| PGN, Seven Tag Roster | **Portable Game Notation**. Text for chess games, including tags and SAN movetext. The Seven Tag Roster is Event, Site, Date, Round, White, Black and Result. | [File interfaces][Rif], [canonicalization decision][A11] |
| Player, seat | A stored human or computer identity. A seat associates a Player and kind with one side of a game. | [Players][Rply], [Domain definitions][Ddomain] |
| Ply | One half-move, by one side. Position index 0 is the start position. Game commands can carry a ply to detect stale state. | [Rules definitions][Drules], [protocol][A5] |
| Promotion | Replacing a pawn on the final rank with a legal promotion piece. The GUI's promotion picker completes the move choice. | [Chess rules][Rrule], [GUI][A6] |
| Rated, unrated | A rated game may update the two Players' ratings on its one mode track. Unrated games have no Elo update. Rating and aggregation exclusions depend on the game type. | [Ratings][Relo], [mode policy][A44] |
| Rating history, reset point | Recorded rating points for a Player's track. Reset adds a new view boundary and points while preserving ratings and rated-game counters. | [Players][Rply], [ratings][Relo], [ownership][A74] |
| Register, profile, self-assessment | Registration creates a human Player, with starting category selected by self-assessment. A profile also carries preferences for the selected Player. | [Players][Rply], [ownership][A74] |
| Resign | A confirmed early loss by a human, including from the resume offer where allowed. The applicable rating and statistics policy still applies. | [Chess rules][Rrule], [mode policy][A44] |
| Resume, suspend | Resume restores an eligible unfinished game. Suspend is an interruption that keeps the game resumable and retains the last recorded clocks. | [Game flow][Rgame], [journal][A76] |
| Rewind, view cursor | Read-only review of an earlier position. The front-end's view cursor moves while the live game's state and clocks remain under core control. | [Game flow][Rgame], [game states][A43], [front-ends][A6] |
| SAN | **Standard Algebraic Notation**. Chess move text such as `e4` or `Nf3`, used for PGN movetext and typed moves. | [Rules definitions][Drules], [protocol][A5] |
| Self-play | The same Player occupies both seats, where the matchup permits it. It is unrated and excluded from W/L/D aggregates. | [Players][Rply], [ratings][Relo], [test strategy][Test] |
| Side to move, STM | The side entitled to make the next move. In the engine and evaluation code it also determines the sign conversion or the interpretation of mate at a terminal position. | [Engine definitions][Dengine], [data model][A72] |
| Stalemate | The side to move is not in check and has no legal move. The result is a draw. | [Chess rules][Rrule], [game states][A43] |
| Strict, Training | Strict is the default mode. It allows optional clocks and bars human-requested in-game analysis and takeback. Training is untimed human–computer play, permits those actions as policy allows, and has its own rating track. | [Players][Rply], [mode policy][A44] |
| Takeback | An allowed Training undo of the human move and, if already made, the computer reply, bounded by the human's first turn. Rewind only changes the view. | [Chess rules][Rrule], [mode policy][A44] |
| Threefold repetition, repetition key | A repeated position as defined by the rules, identified by an exact position key. The third occurrence ends the project game automatically. | [Chess rules][Rrule], [Rules definitions][Drules] |
| Transposition | Reaching the same position by a different move order. ECO lookup is by position and therefore uses the same entry. | [Per-game statistics][Rdata] |
| UCI move, coordinate move | A move encoded by its source and destination squares, with a promotion suffix where needed, such as `e2e4` or `e7e8q`. UCI also names the engine protocol. | [Rules definitions][Drules], [protocol][A5] |
| Variation, what-if, anchor ply | A speculative line from a chosen position without mutating the live game. A saved variation records its anchor ply and PGN variation text and is associated with the game. | [Analysis][Rana], [data model][A72] |
| Void, voided game | A terminal history record with no result or rating effect, for example after reset voids an unfinished game. Use the applicable DAT-7 recovery wording for unreadable cases. | [Players][Rply], [game states][A43], [recovery requirements][Rdata] |
| W/L/D | **Wins, losses and draws** counted in eligible statistics, with mode distinctions and exclusions such as self-play and voided games. | [Per-game statistics][Rdata], [rating and gameplay tests][Test] |
| Watcher | The human front-end role in c–c. The watcher controls pacing and can abort subject to policy. | [Game flow][Rgame], [front-ends][A6] |

## Engine, analysis and calibration

| Term | Definition and project context | Source |
|---|---|---|
| Accuracy, centipawn loss, `cp_loss` | Accuracy is represented by per-move and average centipawn loss. The loss measures the fall in evaluation for the mover where applicable. Mate cases can leave it empty. | [Per-game statistics][Rdata], [analysis algorithms][Dapp12] |
| Analysis-used mark, `analysis_used` | Recorded indication that live analysis was used. The accepted grant path controls when it is durable and when results may be returned. | [Analysis][Rana], [game entity][A72] |
| Background evaluation, analysis job | Queued post-game work that stores evaluation by ply. `AnalysisWorker` claims and processes the work after the game ends. | [Result sequence][A54], [per-game statistics][Rdata] |
| Calibration, reference setting | Pre-release strength checks compare computer categories against reference settings using head-to-head games, statistical stopping and reports. The App owns the run, and CI schedules it. | [Build and release][A21], [computer Players][A46], [test strategy][Test] |
| Centipawn, `cp`, mate score, `mate = 0` | A centipawn is one hundredth of a pawn used as an evaluation unit. Stored scores use White's point of view. `mate = 0` denotes checkmate in the position after that ply, won by the mover. | [Data model][A72], [Store design][Dstore], [analysis algorithms][Dapp12] |
| Depth, depth limit | Depth is the engine's reported search depth. A personality's depth limit bounds that aspect of its search. | [Engine requirements][Reng], [computer Players][A46] |
| Engine, Stockfish, engine pin | Stockfish is the bundled UCI chess engine. The pin identifies the approved Stockfish release and verified build-time artifact. Tag-commit provenance and archive-checksum enforcement are separate. | [IF-4][Rif], [build and release][A21], [IF-4 and release view][Rif] |
| Engine gateway, purpose tag | The core's engine entry point checks a search's purpose and game policy and validates the result. Purpose identifies the request type, for example computer move, live analysis, post-game analysis or calibration. | [Engine gateway][A45] |
| Engine pool, instance, lane | The pool allocates engine instances to work. An instance is a Stockfish child process plus its driver task. Lanes distinguish foreground and background work as applicable. | [Engine process management][A47], [Engine definitions][Dengine] |
| Engine search, best move, draining | A search is a UCI `go` to `bestmove` exchange. Draining discards output from an abandoned search through its terminal `bestmove`. | [Engine definitions][Dengine], [engine process management][A47] |
| Eval, evaluation, evaluation flag | An engine assessment expressed as centipawns or mate. The stored evaluation flag indicates inaccuracy, mistake or blunder. A clock flag fall is distinct. | [Analysis][Rana], [data model][A72] |
| Error permille, error rate, seeded randomness | Permille is parts per thousand. Fixed computer parameters use an integer error permille. A seeded pseudo-random draw can select a non-best line reproducibly for a computer personality. | [Computer Players][A46], [data model][A72] |
| Live analysis, post-game analysis | Live analysis is human-requested during eligible Training play. Post-game analysis reviews a completed or otherwise eligible saved game. Background evaluation is a separate job. | [Analysis][Rana], [engine gateway][A45] |
| Max think time, move budget, `movetime_ms` | Max think time is the applicable Player or watcher's preference. A computer move budget combines limits from personality, that preference and the clock when applicable. | [Engine requirements][Reng], [computer Players][A46] |
| MultiPV, PV | **Multiple principal variations**, or candidate lines, for a position. A **principal variation** is the engine's best continuation for its evaluated line. | [Engine requirements][Reng], [analysis][Rana] |
| NNUE | **Efficiently updatable neural network** used by Stockfish for evaluation. The bundled network supports the offline design. The separate licence question remains TBC-11. | [Offline operation][A81], [licence and pin records][Rreg] |
| Personality, low-skill method, skill level | A generated computer's fixed engine settings. Lower-strength classes below the pinned UCI Elo range use non-Elo knobs, including skill, depth and seeded errors. | [Engine requirements][Reng], [computer Players][A46] |
| RNG, `Rng`, seed, SplitMix64 | **Random number generator**. The seeded generator gives repeatable roster generation and engine error picks in the relevant contexts. SplitMix64 is the named algorithm. | [Core structure][A41], [computer Players][A46] |
| SPRT | **Sequential probability ratio test**. Calibration uses the accumulating match results to test strength hypotheses and decide when to stop. | [Build and release][A21], [computer Players][A46] |
| UCI, `UCI_Elo`, `UCI_LimitStrength` | **Universal Chess Interface**, a text-based engine protocol over standard input and output. The two named engine options specify the target strength and whether it is limited. | [Engine requirements][Reng], [engine process management][A47] |
| UCI handshake, readiness probe, pin range | The `uci` and `isready` exchanges identify options and readiness. The roster uses an approved fixed Elo range for the pinned release. Search uses the gateway's runtime clamp per design. | [Computer Players][A46], [engine process management][A47], [D-112][A11] |

## Core, protocol and front-ends

| Term | Definition and project context | Source |
|---|---|---|
| Actor, mailbox | A state-owning task that processes incoming messages. Each live game has a `GameSession` actor and queued messages, while longer engine work happens through its gateway. | [Game sessions][A42], [concurrency][A48] |
| Adapter, transport | An adapter maps a front-end or protocol boundary to the core. The transports are direct in-process calls, Tauri IPC and loopback WebSocket. | [Architecture principles][A1], [transports][A52] |
| Allowed actions, policy | The core's determination of which actions the mode, matchup and state permit. Front-ends use `allowed_actions` to render controls and the core validates requests. | [Core structure][A41], [mode policy][A44] |
| API | **Application programming interface**. The core provides commands, queries and events, plus public library entry points and test seams documented by contract. | [Protocol][A5], [crate graph][A32], [App design][Dapp] |
| App shell, desktop shell, sidecar | The Tauri host provides desktop wiring. A sidecar is a separately executable helper bundled with the app, here the engine. | [Front-ends][A6], [packaging][A82] |
| Attach, detach, subscribe | A front-end connects to a session, receives game events and can leave. Detach and shutdown follow the applicable session and persistence rules. | [Game sessions][A42], [protocol][A5], [journal][A76] |
| Backpressure, bounded queue | A queue has a limit and applies a specified response when full. Move saving, engine work and outbound frames have separate contracts. | [Concurrency and limits][A48], [CR-58][R58] |
| Base64, Blob, frame | Base64 represents bytes in text. The protocol uses frames to carry encoded file data within the message cap. A browser Blob represents received bytes for export. | [Transports][A52] |
| Board model, reducer, effects | The board model is the shared selection state. A reducer computes updated state from an input. Effects call the core or perform work outside the pure reducer. | [Front-ends][A6], [board decision][Aboard] |
| Build-time, run-time, offline | Build-time work may acquire dependencies. Run-time work occurs when using the Game, including first launch, and is local without Internet access. | [Context][A2], [build and release][A21], [offline operation][A81] |
| CLI, TUI, GUI, UI | **Command-line interface**, **terminal user interface**, **graphical user interface**, and **user interface**. CLI denotes the executable/front-end and its run modes. TUI is its full-screen terminal mode. GUI is the shared graphical client. | [Context][A2], [front-ends][A6] |
| Client, server, peer, front-end | The Game's front-ends present controls and render state. The local server delivers the web GUI and protocol. Peer/network play appears as future work. | [Context][A2], [protocol][A5], [network play][A84] |
| Command, query, event, domain fact, outcome | A protocol command requests an action, a query requests information, and an event reports a state change to clients. A domain command and the resulting facts/outcome belong to the game rules and persistence boundary. | [App definitions][Dapp], [protocol][A5], [Domain definitions][Ddomain] |
| Configuration, preferences, settings | Configuration selects process startup options, for example the server port. Preferences apply to a Player. Application settings hold project-wide values such as the last selected Player or roster seed. | [Front-ends][A6], [data model][A72], [D-24][A11] |
| Core, facade, re-export, wire type | The shared App core owns the behavior. Its facade exposes a curated surface. A re-export makes a named type available at that surface. A wire type is a value shape used in serialised messages. | [Crate dependency graph][A32], [protocol][A5] |
| CPU, OS, on-device | **Central processing unit** and **operating system**. Chess runs on the user's Mac, with the target OS and CPU architectures specified by PLAT-2. | [Context][A2], [platform requirements][Rplat] |
| Crate, workspace, feature flag, dependency edge | A Rust crate is a compilation unit, and a workspace groups packages. Features select build options. An edge shows one component's allowed dependency on another. | [Crate dependency graph][A32], [baseline versions][A34] |
| DTO | **Data transfer object**. A value shape at a boundary, such as the protocol representation of a game. | [Decisions D-50 and D-84][A11] |
| F1, F2 | Function keys. The CLI design uses F1 for Help and F2 for Move now when permitted. They differ from similarly numbered findings. | [CLI][A6], [mode policy][A44] |
| Fake, spy, fault injection, seam | A fake supplies controlled substitute behavior, a spy records calls, and fault injection creates controlled failures. Seams allow approved substitution. Store tests use a real temporary Store and its failure controls. | [Architecture principles][A1], [core structure][A41], [App definitions][Dapp] |
| Focus ring, roving tabindex, live region | Visible focus indicates the current keyboard target. Roving tabindex moves the board's tab stop among cells. A live region announces changes to assistive technology. | [Accessibility details][A83], [board decision][Aboard] |
| Front-end session, game session, session registry | A front-end session is one attached client context and its active Player. A game session owns one live game's state. The registry coordinates those sessions. | [Game sessions][A42], [App definitions][Dapp] |
| Handshake, `hello`, protocol version | Initial exchange used to agree compatible protocol use. The protocol defines its handshake, version checks and the required response on a mismatch. | [Reliability and versioning][A56] |
| Headless, plain mode, TTY, PTY | Headless is a scripted CLI run. Plain mode is line-oriented terminal I/O. **TTY** means teletype/terminal in this context. **PTY** is a pseudoterminal used to exercise interactive behavior in tests. | [CLI][A6], [test strategy][Test] |
| Host, Origin, allow-list | Host identifies the request's destination authority. Origin identifies its web source. The loopback server checks allowed Host and Origin values. | [Transports][A52], [cross-cutting concerns][A8] |
| HTTP, WS, WebSocket, TCP | **Hypertext Transfer Protocol** serves the local web client. **WS** abbreviates WebSocket, the bidirectional session transport. **Transmission Control Protocol** is the underlying connection transport. | [Context][A2], [transports][A52] |
| Idempotence, request ID, cache, retry | An idempotent operation can be repeated without repeating its effect. Request identifiers and bounded response reuse apply to selected requests. Journal replay uses sequence progress to avoid reapplying events. | [Reliability and versioning][A56], [journal][A76] |
| I/O, IPC | **Input/output** covers external effects such as files or terminals. **Interprocess communication** is used here for Tauri host communication and is distinct from in-process Rust calls. | [Architecture principles][A1], [transports][A52] |
| In-process | A core call inside the embedding application's process. The CLI needs no persistent background server for these calls. | [Context][A2], [transports][A52] |
| Input buffer, alternate screen, terminal hygiene | The CLI holds typed input and can enter a separate full-screen terminal display. On exit it restores terminal state under the CLI contract. | [CLI][A6] |
| JSON | **JavaScript Object Notation**. A structured text format used for protocol values, exported data and journal payloads where specified. | [Protocol][A5], [file interfaces][Rif], [journal][A76] |
| Localhost, loopback, `127.0.0.1` | The local machine and network address path that returns traffic to it. The server listens only on loopback. | [Context][A2], [transports][A52] |
| Message envelope, error catalogue | Common message fields wrapped around the operation payload. The error catalogue defines codes, sources and their front-end meaning. | [Protocol][A5], [error catalogue][A55] |
| Mode renderer, accessible overlay, visual board | The GUI overlays its keyboard-accessible grid on the pointer-capable chessground display. Both share the same board selection state. | [GUI and desktop][A6], [board decision][Aboard] |
| Pure function, functional core, imperative shell, trait | Pure computation returns values from inputs without external effects. The shell handles effects. Rust traits describe shared behavior for approved implementation and test seams. | [Architecture principles][A1], [core structure][A41] |
| Reconnect, resync, snapshot, stale position | A client can reconnect and refresh from a snapshot, a point-in-time core view. Stale position means the client acted against a position that no longer matches, for example after a higher ply. | [Protocol][A5], [reliability and versioning][A56] |
| Reflow, viewport, orientation | A front-end adapts its layout to the available display area. Board orientation determines which side is shown at the bottom, independently of game state. | [Front-ends][A6], [board decision][Aboard] |
| Signal, Ctrl-C, terminal control | OS signals and terminal keys take distinct paths under the CLI run-mode contract. Ctrl-C is a key in the TUI where specified. Common signal names are listed below. | [CLI][A6], [CLI requirements][Rcli] |
| `SIGCONT`, `SIGHUP`, `SIGINT`, `SIGSTOP`, `SIGTERM`, `SIGTSTP` | Continue, hangup, interrupt, stop, terminate and interactive terminal-stop signals. Their run-form effects come from the stage-appropriate CLI decisions, not from expanding the names. | [CLI][A6], [CLI requirements][Rcli], [CLI signal handling][Rcli] |
| Raw mode, job control, `ISIG` | Terminal raw mode gives the program direct input handling. Job control suspends and continues processes. `ISIG` is the terminal flag controlling generation of signals from specified input characters. | [CLI][A6], [D-111][A11] |
| Stderr, stdin, stdout | **Standard error**, **standard input** and **standard output**. CLI diagnostics, input, PGN output and the engine text channels use the applicable streams. | [CLI][A6], [engine process management][A47] |
| Tick, Hz, spinner | A periodic UI timer. **Hertz** means updates per second. Display refreshes can update countdowns or indicate background work while domain clock state stays in the core. | [CLI event loop][A6], [concurrency][A48] |
| TOML, `config.toml` | **Tom's Obvious Minimal Language**. The process configuration file uses this text format, with the documented precedence over defaults. | [Baseline versions][A34], [D-24][A11] |
| TS, TSX, JS, type generation | **TypeScript**, its JSX-capable source syntax, and **JavaScript**. Rust protocol types are exported into TypeScript using `ts-rs`; UI builds produce assets embedded by web and desktop hosts. | [Crate dependency graph][A32], [protocol][A5], [GUI][A6] |
| URL, URI scheme, `ws://` | **Uniform resource locator** and **uniform resource identifier** syntax. The GUI uses a local HTTP URL and the `ws://` WebSocket scheme for its core connection. | [Transports][A52], [GUI][A6] |
| UAX #29, Unicode, grapheme cluster, NFC | **Unicode Standard Annex #29** describes text segmentation. Grapheme clusters are the counted user-perceived units for Player names. **Normalization Form C** is the specified canonical Unicode normalisation for those names. | [Player identity][Rply], [data model][A72] |
| Wire and serialisation | The wire is the protocol representation carried between client and core. Serialisation converts values into representation such as JSON or defined text fields. Direct calls use the same protocol value shapes. | [Protocol][A5], [transports][A52] |
| Worker, dispatcher, gateway | A worker performs queued work. A dispatcher routes incoming commands and queries, and a gateway controls a subsystem boundary such as engine access. | [Core structure][A41], [engine gateway][A45] |

## Persistence, recovery and stored data

| Term | Definition and project context | Source |
|---|---|---|
| Apply, applier | Write the effect of a journal record into SQLite. The applier coordinates queued work in journal order within its contract. | [Store definitions][Dstore], [journal][A76] |
| Atomic, transaction, commit, rollback | Atomic work takes effect as a unit. A database transaction groups writes under an invariant, commits them together or rolls them back. | [Data ownership][A74] |
| Backup, restore, replay | A backup is a database copy at a point in time. Restore builds from the chosen copy and replays eligible retained journals. Replay reads and applies recorded facts in order. | [Recovery requirements][Rdata], [journal][A76] |
| `BEGIN IMMEDIATE`, `BEGIN EXCLUSIVE` | SQLite transaction modes used at the documented write boundaries. Immediate obtains the writer reservation at start. Exclusive is used in the architecture's whole-store operations together with their separate cross-process safeguards. | [Data ownership][A74] |
| Busy, writer wait, pending save, stopped save | Busy indicates contention for Store access. A move can be durable in the journal before SQLite apply. CR-58 defines the behavior for saving delayed or stopped, including waiting-to-save endings and their notices. | [Error catalogue][A55], [CR-58][R58] |
| Canonical form, content hash, hash version | The rules crate defines the byte representation used for duplicate identity. The approved format stores a versioned SHA-256 digest and compares hashes of the same canonical-form version. | [Rules definitions][Drules], [D-68][A11], [canonical form design][Drules] |
| Clock checkpoint, wall clock, monotonic clock | A saved clock value supports resume. Wall-clock time dates records. A monotonic clock serves elapsed-time calculations without wall-clock corrections. | [Game flow][Rgame], [journal][A76], [Domain definitions][Ddomain] |
| CRC, CRC-32/ISO-HDLC | **Cyclic redundancy check**, the configured 32-bit corruption check for journal record framing. **ISO** is the International Organization for Standardization, and **HDLC** is High-Level Data Link Control. | [Journal][A76], [stored-format decisions][A11] |
| Data directory, store ID, foreign store | The directory contains the SQLite database and recovery artifacts. The Store ID binds a journal to its originating Store. A foreign journal has a different identity. | [Persistence][A7], [Store design][Dstore] |
| DB, DB file, SQLite, WAL | **Database**, here the shared SQLite file. SQLite's **write-ahead log** records database changes before checkpointing. The Game's separate move journal records game facts for durability and recovery. | [Context][A2], [persistence technology][A71], [journal][A76] |
| DDL, schema, schema version, migration | **Data definition language** defines database objects and constraints. The schema is the structure of persisted data, versioned for migrations. A migration changes that structure under the prescribed backup rule. | [Data model][A72], [persistence versioning][A75] |
| Deduplication, collision, preview/apply | Deduplication recognizes matching games by the approved identity rule. Conflicts during full-data import use the preview and explicit resolution path. PGN import has a separately specified mismatch flow. | [File interfaces][Rif], [interfaces][A57], [data ownership][A74] |
| Durable prefix, last acknowledged length, torn tail | The durable prefix is the successfully synced beginning of a journal. Recovery preserves that state and handles an incomplete trailing record under the recovery rules. | [Journal][A76], [Store design][Dstore] |
| Durability point, `F_FULLFSYNC`, `fsync`, full sync | The durability point is the successful persistence barrier after a journal append. The target's full sync is invoked through standard-library sync on Apple targets. `fsync` names the file sync operation in diagrams or explanatory shorthand; the specified full-sync requirement controls. | [Baseline versions][A34], [persistence technology][A71], [journal][A76] |
| Entity–relationship diagram, ER diagram, row, column | The diagram in §7.2 shows persisted entities and their relationships. A row is one stored occurrence and a column holds one named field. | [Data model][A72] |
| `errno`, `EIO`, `ENODEV`, `ENOSPC`, `ENOTSUP`, `ENOTTY` | OS error number; standard names for input/output error, no such device, no space left, operation not supported and inappropriate terminal/device-control operation. The accepted full-sync startup rule covers any sync probe error. | [Error catalogue][A55], [persistence technology][A71], [decisions D-109 and D-122][A11] |
| Export archive, manifest, archive format version | Full-data export is a ZIP containing PGN and named JSON files. Its manifest carries metadata including the archive version, distinct from schema and journal version. | [File interfaces][Rif], [interfaces][A57] |
| Fact, journal record, codec | A domain event becomes a record in the game journal. The `JournalCodec` maps between these representations. | [App definitions][Dapp], [Domain definitions][Ddomain], [interfaces][A57] |
| File lock, `flock`, advisory lock | A cooperating-process lock on a file. The journal lock gates the right to own or write a live game's journal across processes. | [File primitives][A34], [coordination][A73] |
| Finalize transaction, end-time ordering | The persistence step for a game ending and its associated data. Finalization order matters for ratings shared across games. The applicable CR-58 and recovery rules determine its limits and tie behavior. | [Ownership][A74], [CR-58][R58], [journal][A76] |
| FK, PK, row key, UUID, UUIDv5 | **Foreign key**, **primary key**, a database row identifier, **universally unique identifier**, and its name-based version 5. Internal integer keys stay in Store; domain and wire identities use UUIDs. | [Data model][A72], [decisions D-34 and D-40][A11] |
| Game lease, heartbeat, stale lease, PID | A lease registers displayed live ownership. Heartbeats refresh liveness; elapsed or missing updates can make that metadata stale. A **process identifier** helps identify an owner. The journal lock controls write authority. | [Data model][A72], [coordination][A73] |
| Idempotent replay, sequence number, `journal_seq` | A sequence number orders journal records. Stored `journal_seq` tracks the applied position so eligible records can be replayed without duplicating their effects. | [Data model][A72], [journal][A76] |
| Journal, move log, journal writer | A per-game append-only record of the game state transitions, with compatible recovery and truncation rules. The writer owns append under the file lock. | [Store definitions][Dstore], [journal][A76] |
| Journal degraded, poisoned writer | Degraded means journal failures restrict further mutations under the approved snapshot/action policy. A writer is poisoned when a write failure cannot be rolled back safely, requiring recovery before it can be used again. | [Journal][A76], [decisions D-82 and D-89][A11] |
| Journal rebase, damage, intact run | Rebase rewrites the active history from its intact run under the recovery protocol while keeping the original damaged history. The intact run ends before the first damaged or rejected record as applicable to the recovery case. | [Store definitions][Dstore], [journal][A76], [recovery requirements][Rdata] |
| Journal version, record kind, record payload | The format version identifies the journal encoding. A record kind identifies its event type. The payload carries the fields and uses the encoding fixed by the stored-format decision. | [Journal][A76], [stored-format decisions][A11] |
| `journal/done/`, `journal/unrestored/`, damaged history | Done holds journals retained after applied terminal records. Unrestored retains journals the restore could not apply. Damaged originals and unreadable cases follow their explicit recovery disposition. | [Journal][A76], [Store restore design][Drestore] |
| Mutex, compare-and-set, invariant | A mutex limits concurrent access. Compare-and-set changes a value only if the observed value still matches. An invariant is a property the design preserves across operations or restores. | [Concurrency][A48], [data ownership][A74] |
| Null, nullable, check, unique | Null represents absence. A nullable column allows it. A check predicate or uniqueness constraint prevents disallowed database values. | [Data model][A72] |
| Retention, prune, set-aside | Retention keeps artifacts for recovery. Pruning removes only eligible retained items under a rule. Set-aside preserves old files or logs outside the active Store during recovery. | [Recovery requirements][Rdata], [journal][A76] |
| SHA-256, hex | **Secure Hash Algorithm** with a 256-bit digest. Hexadecimal encodes the digest as 64 digits. The archive checksum and the versioned game-content hash have different inputs and purposes. | [Build and release][A21], [data model][A72] |
| SQL, `PRAGMA`, `VACUUM INTO`, upsert | **Structured Query Language**. SQLite pragmas configure or query database behavior. `VACUUM INTO` writes a database copy. An upsert inserts or updates a row as its key dictates. | [Persistence technology][A71], [ownership][A74] |
| Start fresh, recover, restore | Start fresh creates a usable new Store under the prescribed set-aside rule. Restore reconstructs from a chosen backup and eligible journals. Recovery covers the separate paths and their status checks. | [Recovery requirements][Rdata], [journal][A76] |
| Store, shared writer, Store thread | The Store owns SQLite access. The shared writer is the one write connection and its servicing thread in a process. CR-58 puts short waits and retries under separate writer rules. | [Concurrency][A48], [Store definitions][Dstore], [CR-58][R58] |
| System of record, authoritative journal | The system of record owns writes for the named entity. For conflicting recorded game moves, the journal is authoritative under its recovery rule. | [Data ownership][A74], [journal][A76] |
| Untracked game, waiting history | Later-stage design uses untracked for games held in memory without recording or rating. Waiting history is journal data not applied to SQLite. They have different recovery rules and approval status. | [CR-58][R58], [database direction evidence][DBreview] |
| UTC, timestamp, `wall_ms`, `mono_ms` | **Coordinated Universal Time**. Record stamps distinguish wall time for persistent dates and monotonic elapsed time. The `_ms` suffix denotes milliseconds. | [Journal][A76], [Domain definitions][Ddomain] |
| `zip`, ZIP, TSV, UTF-8, Latin-1 | ZIP is the archive format used for full-data transfer. **Tab-separated values** are used in the opening data. **Unicode Transformation Format, 8-bit** and ISO-8859-1 (Latin-1) are used as specified by the PGN reader's per-payload encoding rule. | [Interfaces][A57], [offline operation][A81], [decisions D-95 and D-96][A11] |

## Platforms, accessibility, security and build

| Term | Definition and project context | Source |
|---|---|---|
| AA, WCAG | **Web Content Accessibility Guidelines**, conformance level AA. UI-7 controls the exact project checks, including the accepted text-contrast interpretation. | [UI requirements][Rui], [accessibility][A83] |
| Ad-hoc signing, Developer ID, notarization, quarantine, Gatekeeper | Ad-hoc signing attaches a local code signature without a Developer ID identity. Notarization is Apple's separate distribution check. Quarantine metadata can trigger macOS Gatekeeper checks on a downloaded or copied app. | [PLAT-1 and PLAT-6][Rplat], [packaging][A82] |
| ANSI, ASCII, CSI | **American National Standards Institute**, **American Standard Code for Information Interchange**, and **Control Sequence Introducer**. The terminal design uses control sequences and offers an ASCII board style. | [CLI][A6], [risk register][Arisk] |
| APFS, volume | **Apple File System**. The expected default local volume is APFS. Store opening probes the required durability primitives in its actual data directory. Other volume behavior is subject to ASM-11. | [Persistence technology][A71], [open items][A14] |
| ARIA, `aria-hidden`, `aria-live`, grid, gridcell | **Accessible Rich Internet Applications**. ARIA marks the keyboard board overlay as a grid with cells, supplies announcements and hides the duplicate visual representation from assistive technology. | [GUI][A6], [board decision][Aboard], [accessibility][A83] |
| `arm64`, `aarch64`, `x86_64`, universal binary | Target CPU architecture names. Apple silicon uses arm64. Intel Macs use x86_64. A universal build holds both slices. Rosetta execution on Apple silicon does not verify behavior on Intel hardware. | [Platform requirements][Rplat], [packaging][A82], [open items][A14] |
| AVX, AVX2, CPU dispatch | **Advanced Vector Extensions**, including the second-generation AVX2 instruction-set extension. Runtime CPU dispatch selects supported engine instructions within an architecture slice. This is distinct from the presence of both slices. | [Packaging][A82], [risks][Arisk] |
| Cargo, rustc, npm, SDK | Rust package/build tool, Rust compiler, JavaScript package tooling, and **software development kit**. The release builds use their pinned baseline and the specified Xcode SDK. | [Baseline versions][A34], [packaging][A82] |
| CC0, GPL, MIT, MPL, NCSA, Apache-2.0, Zlib | **Creative Commons Zero**, **GNU General Public License**, **MIT License** named for Massachusetts Institute of Technology, **Mozilla Public License**, **University of Illinois/National Center for Supercomputing Applications open-source licence**, **Apache License 2.0**, and the **zlib licence**. These are dependency and asset audit identifiers. TBC-11 governs the pending Stockfish licence questions. | [Baseline versions and admissions][A34], [decision D-104][A11], [requirements register][Rreg] |
| CDN, asset bundle, embed | **Content delivery network**. Game assets ship locally instead of relying on a CDN at runtime. Embedding makes built assets part of the server or desktop application. | [Offline operation][A81], [context][A2] |
| CI, lint, coverage, gate of record | **Continuous integration** runs repeatable checks. Lint checks source and configuration rules, and coverage measures code exercised by tests. CI invokes the project's named check script. | [Build and release][A21], [testing architecture][A9], [test strategy][Test] |
| CORS, CSP, DNS | **Cross-Origin Resource Sharing**, **Content Security Policy**, and **Domain Name System**. The local web design limits origins and resource loading and uses Host/Origin validation to address local browser risks such as DNS rebinding. | [Transports][A52], [context][A2], [risks][Arisk] |
| CSS, SVG, document object model (DOM) | **Cascading Style Sheets**, **Scalable Vector Graphics** and **Document Object Model**. The GUI uses CSS for layout and themes and bundles visual assets. DOM-based tooling supports browser-facing component tests. | [GUI][A6], [baseline versions][A34] |
| CVE, RustSec, VEX | **Common Vulnerabilities and Exposures** identifier, the Rust advisory source, and **Vulnerability Exploitability eXchange**. The dependency checks and exception decisions track exposure or reasons a finding does not affect the shipped product. | [Baseline versions][A34], [decisions D-103 and D-104][A11] |
| `.app`, `.dmg`, App bundle, disk image | A macOS application bundle and disk-image format. The app bundles the desktop shell, GUI, CLI and engine per deployment requirements. | [Build and release][A21], [packaging][A82] |
| GB, MB, MiB, byte, ms, s | **Gigabyte**, **megabyte**, **mebibyte** (2²⁰ bytes), byte, millisecond and second. Keep the unit printed by the applicable requirement or estimate, especially for PGN and transport size limits. | [Concurrency and limits][A48], [transports][A52] |
| LTS, MSRV, pin, lockfile | **Long-term support** for a toolchain line, **minimum supported Rust version**, fixed version selection, and the dependency resolution file. A pin is a project choice; MSRV sets compatibility constraints. | [Baseline versions][A34], [decisions][A11] |
| macOS Tahoe, M1/M3/M4, Intel | The named macOS baseline release, Apple silicon chip generations, and the Intel platform supported per PLAT-2. The named performance baseline and platform matrix serve different verification purposes. | [Platform requirements][Rplat], [packaging][A82], [risks][Arisk] |
| NAT, TLS, relay, WASM | **Network address translation**, **Transport Layer Security**, an intermediary forwarding connection traffic, and **WebAssembly**. These appear in future-network or rejected-design discussions. The v1 architecture remains local. | [Network play planning][A84], [context][A2], [decisions][A11] |
| Nightly, stable toolchain | Nightly calibration is a scheduled run. The version policy uses the stable Rust toolchain, even for nightly runs. | [Build and release][A21], [baseline versions D-76][A34] |
| `PATH`, symlink, `TMPDIR`, XDG | `PATH` is the shell's executable search path. A symbolic link gives the CLI a path to the bundled executable. `TMPDIR` is the temporary directory environment setting. XDG is the conventional name for the freedesktop.org directory-base specification; here it appears only as an alternative to the project’s macOS paths, not as an adopted storage decision. | [Context][A2], [packaging][A82], [decisions][A11] |
| Release engineer, release checklist, platform matrix, source offer | The release engineer is the project's build-role owner. The checklist records release evidence, including supported platform verification. A source offer documents the bundled engine source availability under the project's licence process. | [Build and release][A21], [platform requirements][Rplat], [packaging][A82] |
| SEI CERT | The **Software Engineering Institute** CERT coding-standard family. The project applies its intent with Rust and TypeScript tool checks and makes no conformance claim. | [Cross-cutting concerns][A8], [engineering profile][SWE] |
| Tauri, WKWebView, WebKit | Tauri hosts the macOS application and its IPC bridge. WKWebView is Apple's embeddable WebKit web view, which presents the bundled GUI. | [Context][A2], [desktop shell][A6] |
| Terminal.app, iTerm2, tmux, screen | Terminal.app and iTerm2 are named terminal targets. tmux and screen multiplex terminal sessions and can affect resize behavior. | [CLI][A6], [platform requirements][Rplat], [risks][Arisk] |
| Theme, high contrast, screen reader, VoiceOver | Themes control board, piece and UI appearance. High contrast is a theme characteristic under UI-7, and VoiceOver is the macOS screen reader used in accessibility checks. | [UI requirements][Rui], [accessibility][A83], [test strategy][Test] |
| WWDC | **Worldwide Developers Conference**. The project references Apple's platform announcements in the Intel support risk discussion. | [Risks][Arisk] |

### Named dependency and crate labels

These labels identify components in the dependency views. The notes describe the architectural role. The dependency tables and decision records govern versions and admission.

| Label | Role in the project | Source |
|---|---|---|
| `chess-rules`, `chess-domain` | Pure chess rules and notation, and pure game state, policy, clocks, ratings and roster logic respectively. | [Crate graph][A32], [crate responsibilities][A33] |
| `chess-app`, `chess-store`, `chess-engine` | Shared application facade and services, SQLite/journal persistence, and Stockfish process control respectively. | [Crate graph][A32], [crate responsibilities][A33] |
| `chess-cli`, `chess-server`, `desktop/src-tauri`, `ui/` | The CLI, loopback web adapter, desktop host and shared graphical front-end source. | [Crate graph][A32], [front-ends][A6] |
| shakmaty, in-crate PGN reader, pgn-reader | shakmaty provides core chess primitives. The project owns its PGN tokenizer/reader. The older external pgn-reader reference is historical under D-93. | [Crate responsibilities][A33], [internal interfaces][A57] |
| ratatui, crossterm, clap | Terminal rendering widgets, terminal events/control, and command-line argument parsing respectively. | [Crate responsibilities][A33], [CLI][A6] |
| axum, rust-embed, `ws` feature | HTTP and WebSocket server, embedding of built assets, and the WebSocket build capability. | [Crate graph][A32], [baseline versions][A34] |
| rusqlite, libsqlite3-sys | Rust SQLite interface and the low-level package providing the SQLite library to the build. | [Baseline versions][A34], [persistence technology][A71] |
| tokio, tokio-util, futures-util, tokio-stream | Async runtime, cancellation and related helpers, future utilities, and stream adapters where admitted. | [Baseline versions][A34], [concurrency][A48] |
| unicode-segmentation, unicode-normalization | Unicode grapheme segmentation and normalization used in Player identity validation. | [Crate graph][A32], [Player identity][Rply] |
| serde, serde_json, ts-rs, uuid | Rust value serialization, JSON serialization, export of TypeScript type definitions, and UUID handling respectively. | [Crate graph][A32], [protocol][A5] |
| toml, tracing, tracing-subscriber, thiserror | Configuration parsing, diagnostic events, diagnostic formatting, and Rust error definitions. `tracing-appender` is a historically listed logging package dropped by D-102. | [Baseline versions][A34], [decision D-102][A11] |
| zip, sha2, base64, crc32fast, getrandom, tempfile | Archive encoding, secure hashing, byte-to-text encoding, journal CRC, OS random bytes, and temporary files or directories for tests. | [Admissions][A341] |
| React, react-dom, Vite, `@vitejs/plugin-react`, chessground | UI components and browser rendering, front-end build and its React integration, and the chosen board display/pointer adapter. The board study lists react-chessboard as a fallback. | [GUI][A6], [board decision][Aboard], [baseline versions][A34] |
| Tauri packages, `tauri-build` | Desktop framework, client bindings, command-line build tools and Rust build-time support for the host. The crate graph and dependency admissions identify the package surfaces. | [Baseline versions][A34], [admissions][A341], [desktop shell][A6] |
| `tsc`, TypeScript aliases, ESLint | TypeScript compiler and the approved toolchain/alias arrangement for compiler versus lint compatibility. ESLint and typescript-eslint check the front-end code. | [Baseline versions][A34], [decision D-103][A11] |
| Vitest, Testing Library, jsdom, Playwright | Test runner, component/query tests, DOM emulation, and browser automation used according to the accepted frontend testing choices. Named `@types/` packages supply compile-time type declarations. | [Admissions][A341], [testing architecture][A9] |
| proptest, insta, cargo-insta, cargo-mutants, cargo-llvm-cov | Property, snapshot, snapshot approval tooling, mutation and coverage checks. | [Baseline versions][A34], [test strategy][Test] |
| cargo-deny, cargo-audit, npm audit | Dependency licence/advisory and package audit tools. The approved gate policy determines which findings and dependency sets affect release. | [Build and release][A21], [baseline versions][A34], [decisions][A11] |
| expectrl, vt100, axe | PTY automation, terminal-output interpretation, and automated browser accessibility tests. | [Baseline versions][A34], [accessibility][A83], [test strategy][Test] |
| Lichess chess-openings | Pinned dataset from which the bundled ECO lookup is generated. | [Offline operation][A81], [per-game statistics][Rdata] |

## Verification, decisions and reference notation

| Term or notation | Definition and project context | Source |
|---|---|---|
| Allocation, traceability, reverse check | Allocation assigns a primary component. Traceability links requirements to design and verification evidence. A reverse check looks for elements without a driving requirement. | [Requirements traceability][A10] |
| ADR, D-n, CR-n, AMD-n | **Architecture decision record**, numbered architecture decision, **change request** and amendment marker. The Decision Logs and change logs provide their dated sources and dispositions. | [Decisions][A11], [architecture change log][Alog], [requirements change log][Rlog] |
| ATAM, R0–R3, review board | **Architecture Tradeoff Analysis Method**. R0–R3 are architecture review-effort tiers, and the review board examines the relevant trade-offs and risks. | [Door type and review records][A113] |
| Baseline, B21, G-4 | A controlled version of project scope and evidence. B21 is the local Phase 3 plan baseline for CR-60. G-4 is the Phase 3 exit gate under that plan. | [B21 baseline][B21] |
| Bead, Beads | A tracker issue (bead) and the project's durable issue tracker. Architecture references such as `chess-a0r.3.175` identify specific records. | [B21 baseline][B21], [decisions][A11] |
| E2E, U/I/E/M | **End-to-end**. The requirements' test-level shorthand denotes unit, integration, end-to-end and manual checks. Follow the explicit method and pass criterion of the case. | [Requirements conventions][R], [test strategy][Test] |
| EST, ESTIMATE, TBD, TBR, TBC | Estimate, **to be determined**, a detail **for review**, and **to be confirmed**. Use the owner, scope, measurement or source-check entry in the register rather than inferring that a marker settled the value. | [Requirements conventions][R], [requirements register][Rreg] |
| Fitness function, FF-n | Architectural test or measurable condition that protects a named decision. Architecture §9 links project fitness functions to verification activities. | [Testing architecture][A9] |
| G0–G3, software design gate | G0 applies to changes without design effect; G1 is the one-component desk-review class. G2 covers wider design changes. G3 includes public or stored-format decisions under the project's gate rules. These classes differ from project phase gates and R tiers. | [Engineering profile][SWE], [decision records][A113] |
| ID, code, identifier prefix | **Identifier**. Document references such as Q75 and DAT-58 point to a recorded question or requirement. The letters and assigned number together identify the record. | [Requirements conventions][R], [decisions][A11] |
| Invariant test, mutation test, property test, snapshot test | Checks preserved conditions, validates whether tests detect injected code changes, checks properties over varied inputs, or compares a captured output with an approved reference respectively. | [Testing architecture][A9], [test strategy][Test] |
| OBS, RAN, INF, UNV | **Observed**, **run**, **inferred**, and **unverified** evidence tags. A source observation or inference does not itself establish a test result. | [Baseline versions][A34], [engineering profile][SWE] |
| One-way door, two-way door, revisit trigger | A one-way decision is difficult to reverse, for example stored format after release. A two-way decision can be reversed at manageable cost. A revisit trigger names the reason to reconsider it. | [Decision characteristics][A113] |
| Perft, fixture, golden test, round trip | Perft counts legal move-tree nodes at a specified depth. A fixture is a reproducible input. A golden test compares to a known expected output. A round trip checks which information survives conversion and back. | [Test strategy][Test], [Chess rules][Rrule] |
| PM, SE, SA, SWE, SDD | **Program manager**, **systems engineer**, **system architect**, **software engineering/engineer** by context, and **Software Design Description**. The SDDs describe each component's controlled design. | [B21 baseline][B21], [engineering profile][SWE] |
| Requirement namespaces | `PLAT` platform, `PLY` Player, `GAME` game, `RULE` chess rules, `ENG` engine, `DAT` data, `ELO` rating, `UI` interface, `ANA` analysis, `GUI` graphical, `CLI` command line, `NFR` non-functional, and `IF` file/engine interface. | [Requirements][R], [requirements allocation][A10] |
| Review and design references | `Q` answer history, `OQ` open question, `ASM` assumption, `R` or `RISK` risk, `FIND` or `FND` finding, `DD` design entity, `ALG` algorithm, `IFP/IFR` provided/required interface, `SF` stored-format decision. Numbered worksheet codes remain references to their records. | [Decisions][A11], [open items][A14], [App design][Dapp] |
| Test and function references | `F` function, `UC` use case, `UT` unit test, `CT` component test, `EI` engine integration, and `PV-DB` database verification case. Numbered local measures such as FF and formal case IDs differ from a diagram alias. | [Testing architecture][A9], [test strategy][Test], [CR-58][R58] |


## Architecture coverage and trace

The following matrix maps every numbered architecture section and subsection, relevant unnumbered subordinate heading, and every Mermaid diagram in the current `docs/architecture.md` inspected on 2026-12-06 (2,371 lines). “Glossary coverage” identifies the applicable table group and representative entries; the tables include domain terms, abbreviations, named components, protocol/persistence terms and reference notation. Diagram identifiers D01–D14 are assigned by source order and are not project IDs. Literal API/type/enum identifiers remain in code formatting; their exact contract shapes are controlled by the relevant requirements or SDD, while the glossary defines their domain meaning where needed.

| Architecture source | Diagram | Covered glossary groups / representative terms | Trace source |
|---|---:|---|---|
| §1 Architectural principles | — | Verification, decisions and reference notation; baseline, allocation, traceability, review tiers | [A1] |
| §2 System context and deployment | D01 | Platforms, accessibility, security and build; CLI/TUI, web server, WebSocket, browser, Tauri, WKWebView, SQLite/WAL, Stockfish | [A2] |
| §2.1 Build and release | D02 | Build/platform group; CI, artifact, offline build, calibration | [A21] |
| §2.2 Allocation blocks | — | Verification group; functional allocation, primary component, requirements and evidence links | [A22] |
| §3 Code organisation | — | Named dependency/crate labels; crate, workspace, dependency edge | [A3] |
| §3.1 Repository layout | — | Named dependency/crate labels; `crates/`, `ui/`, `desktop/`, `third_party/` | [A31] |
| §3.2 Crate dependency graph | D03 | Named dependency/crate labels; dependency direction, feature, admitted dependency | [A32] |
| §3.3 Crate responsibilities | — | Named dependency/crate labels; rules/domain/app/store/engine/front-end roles | [A33] |
| §3.4 Baseline versions | — | Platforms/build and named dependency groups; pin, lockfile, MSRV, licence/advisory tools | [A34] |
| §3.4.1 Admissions recorded 2026-11-09 | — | Named dependencies and platform/build groups; admission, feature, licence/advisory status | [A341] |
| §4 The shared core | — | Core/protocol/front-end group; shared core, facade, service, adapter | [A4] |
| §4.1 Internal structure | D04 | Core/protocol group; adapters, services, domain, EnginePool, Store | [A41] |
| §4.2 Game sessions as actors | — | Chess/player/game-state group; session, watcher, slot, detach | [A42] |
| §4.3 State machine | D05 | Chess/player/game-state group; awaiting move, engine thinking/error, pause, suspend, resume, end | [A43] |
| §4.4 Mode policy as a single table | — | Chess/player/game-state group; Training, Strict, rating and action policy | [A44] |
| §4.5 Engine gateway and Strict-mode integrity | — | Engine/analysis group; gateway, UCI, request/cancel/retry | [A45] |
| §4.6 Computer Players | — | Chess/player/game-state and engine groups; roster, class/category, strength settings | [A46] |
| §4.7 Engine process management | — | Engine and dependency groups; process, handshake, executable pin | [A47] |
| §4.8 Concurrency and threading model | — | Core/protocol and persistence groups; actor, task, lock, deadline, retry | [A48] |
| §5 Protocol (front-end ↔ core) | — | Core/protocol/front-end group; command, query, event, envelope, schema | [A5] |
| §5.1 Shape | — | Core/protocol group; JSON, UUID, correlation, command/query/event identifiers | [A51] |
| §5.2 Transports | — | Core/protocol and platform groups; IPC, WebSocket, loopback, CORS/CSP/Origin | [A52] |
| §5.3 Example: human move then computer reply | D06 | Chess/game-state and protocol groups; move, ply, journal, sync, retry | [A54] |
| §5.4 Example: game end, rating, and background analysis | D07 | Chess/engine/persistence groups; finalization, Elo, analysis job | [A55] |
| §5.5 Error catalogue | — | Core/protocol group; error code, cause, retryability, user-facing message | [A56] |
| §5.6 Protocol reliability, idempotency, and versioning | — | Core/protocol group; idempotence, stale command, timeout, recovery | [A56] |
| §5.7 Internal interface contracts | — | Core/protocol and named dependency groups; provided/required interface, PGN/FEN/ECO | [A57] |
| §5.8 Two-step PGN import with ECO mismatch question | — | Chess and file-format group; PGN, tag, variation, comment, recovery | [A58] |
| §6 Front-ends | — | Core/protocol/front-end, platform/accessibility groups | [A6] |
| §6.1 CLI: ratatui terminal UI | D08, D09 | Front-end/platform groups; TUI, PTY, terminal signals, crossterm, ratatui | [A61] |
| §6.1 Run modes | — | Front-end/platform groups; run mode and launch invocation | [A61] |
| §6.1 Play screen layout | — | Front-end groups; TUI and minimum terminal geometry | [A61] |
| §6.1 Screens | D08 | Front-end groups; screen navigation, views, command/action labels | [A61] |
| §6.1 Event loop | D09 | Front-end groups; event loop, terminal event, async task and signal | [A61] |
| §6.1 Subcommands and server lifecycle | — | Front-end/platform groups; CLI subcommand, server process and loopback | [A61] |
| §6.2 GUI (web and desktop, one codebase) | D10 | Front-end/platform groups; React, chessground, ARIA, keyboard overlay, WebSocket/IPC | [A62] |
| §6.3 Desktop (Tauri) | — | Platform/build group; Tauri, WKWebView, WebKit, app bundle | [A63] |
| §7 Persistence | — | Persistence group; Store, journal, transaction, backup, restore | [A7] |
| §7.1 Technology | — | Persistence/platform groups; SQLite, WAL, APFS, durability probe | [A71] |
| §7.2 Data model | D11 | Persistence group; entity, primary/foreign key, constraint, canonical hash | [A72] |
| §7.3 Multi-process coordination | D12 | Persistence group; flock, lease, lock owner, transaction | [A73] |
| §7.4 Data ownership and transaction boundaries | — | Persistence group; system of record, authoritative journal, writer | [A74] |
| §7.5 One version everywhere | — | Persistence/core groups; shared Store and front-end consistency | [A75] |
| §7.6 Move journal | D13 | Persistence group; record, sequence, CRC, replay, sync, repair | [A76] |
| §8 Cross-cutting concerns | — | Platform/accessibility/security/build group | [A8] |
| §8.1 Offline | — | Platform/build group; bundled assets, CDN, offline operation | [A81] |
| §8.2 Deployment | — | Platform/build group; signing, notarization, quarantine, universal binary | [A82] |
| §8.3 Accessibility details | D14 | Platform/accessibility group; ARIA, grid/gridcell, VoiceOver | [A83] |
| §8.4 Room for network play later | — | Platform/security group; NAT, TLS, relay, WASM; explicitly future/rejected terminology | [A84] |
| §9 Testing architecture | — | Verification group; fitness function, smoke/soak, property/snapshot/mutation test | [A9] |
| §10 Requirements traceability | — | Verification/decision group; allocation, reverse check, coverage | [A10] |
| §10.1 Allocation: every requirement to one primary component | — | Verification group; primary allocation and rationale | [A10] |
| §10.2 Reverse check: elements without a driving requirement | — | Verification group; orphan design element | [A10] |
| §10.3 Requirement gaps found by this review | — | Verification group; unresolved trace or evidence gap | [A10] |
| §10.4 Disposition of the systems engineer handoff | — | Verification/decision group; accepted, deferred, or open disposition | [A10] |
| §11 Decisions | — | Verification/decision/reference group; ADR, D-n, one-way/two-way door | [A11] |
| §11.1 D-4 GUI board component | — | Verification/decision group; architecture review board and decision record | [Aboard] |
| §11.2 Decision log | — | Verification/decision group; decision status and evidence | [Alog] |
| §11.3 Door type, consequences, and revisit triggers | — | Verification/decision group; constraint, design, policy, gate | [A113] |
| §11.4 Amendment 8 stored-format batch | — | Chess/persistence and reference groups; amendment, settled design/requirement references | [A11] |
| §12 Risks | — | Verification/decision group; risk, likelihood/consequence, handling | [Arisk] |
| §13 Next steps | — | Verification/decision group; phase gate and planned work | [A13] |
| §14 Assumptions and open items | — | Verification/decision group; assumption, TBD/TBR/TBC, owner and closure evidence | [A14] |

### Unresolved terminology findings (engineering stance)

| ID | Severity | Evidence | Impact | Recommended action |
|---|---|---|---|---|
| GLO-F01 | Resolved for scope; reviewer confirmation pending | The inherited glossary draft included an `LV` term, but the current architecture and its 14 Mermaid diagrams contain no standalone `LV` label, and the test strategy does not establish the expansion. | It is not a term required by the current architecture coverage scope. | Remove the inherited `LV` entry; reviewer may reopen only if a controlling source establishes it as in-scope terminology. |
| GLO-F02 | Minor | The inherited draft expanded `XDG` as “X Desktop Group,” but the inspected architecture text does not establish that expansion or adopt the convention. The glossary now describes XDG neutrally as a directory-base specification reference. | A guessed acronym expansion would make glossary text less reliable. | Confirm during independent review whether the architecture’s alternative-reference wording needs a specific normative citation; no directory convention is introduced by this glossary. |
| GLO-F03 | Review required | The draft contains many literal identifiers and prefixes (for example `UCI_Elo`, `GAME`, `FIND`, `DD`, `IFP`, `SIG*`). | A general glossary cannot safely redefine identifier grammar or every API symbol; unexpanded symbols could be mistaken for prose abbreviations. | Requirements reviewer to confirm the boundary used here: natural-language project terms are defined; literal identifiers stay code-formatted and are governed by the cited requirement/SDD contract. |

## Assumptions

- Architecture headings, line references, and diagram order were refreshed against `docs/architecture.md` as present on 2026-12-06. The separate architecture cleanup may still change the controlled version; the PM should re-run this trace after that work is dispositioned.
- Requirements and design documents were consulted for behavior; the requirements file is being edited in a separate task and was treated as provisional during this refresh. Architecture terms that appear only as labels are described without adding behavior.

## Open items (TBD/TBR/TBC)

- GLO-F03 requires independent requirements review and disposition. GLO-F01 is retained as a scope finding; its evidence supports removing the inherited-draft entry.
- Confirm current architecture retains all 14 diagrams and this heading/diagram mapping after the parallel architecture cleanup.

## Questions for you

- None for the engineering draft; the reviewer should resolve GLO-F01 through GLO-F03 or request targeted changes.

## Next step

- Independent requirements review of coverage and consistency against the cleaned architecture and controlling requirements/design sources.

## Source links

[A1]: ../../docs/architecture.md#L18
[A2]: ../../docs/architecture.md#L28
[A21]: ../../docs/architecture.md#L91
[A22]: ../../docs/architecture.md#L134
[A3]: ../../docs/architecture.md#L174
[A31]: ../../docs/architecture.md#L176
[A32]: ../../docs/architecture.md#L216
[A33]: ../../docs/architecture.md#L306
[A34]: ../../docs/architecture.md#L323
[A341]: ../../docs/architecture.md#L381
[A4]: ../../docs/architecture.md#L428
[A41]: ../../docs/architecture.md#L430
[A42]: ../../docs/architecture.md#L516
[A43]: ../../docs/architecture.md#L525
[A44]: ../../docs/architecture.md#L606
[A45]: ../../docs/architecture.md#L648
[A46]: ../../docs/architecture.md#L669
[A47]: ../../docs/architecture.md#L678
[A48]: ../../docs/architecture.md#L690
[A5]: ../../docs/architecture.md#L737
[A51]: ../../docs/architecture.md#L741
[A52]: ../../docs/architecture.md#L774
[A54]: ../../docs/architecture.md#L801
[A55]: ../../docs/architecture.md#L854
[A56]: ../../docs/architecture.md#L889
[A57]: ../../docs/architecture.md#L940
[A58]: ../../docs/architecture.md#L959
[A6]: ../../docs/architecture.md#L999
[A61]: ../../docs/architecture.md#L1001
[A62]: ../../docs/architecture.md#L1128
[A63]: ../../docs/architecture.md#L1179
[A7]: ../../docs/architecture.md#L1190
[A71]: ../../docs/architecture.md#L1192
[A72]: ../../docs/architecture.md#L1205
[A73]: ../../docs/architecture.md#L1427
[A74]: ../../docs/architecture.md#L1436
[A75]: ../../docs/architecture.md#L1470
[A76]: ../../docs/architecture.md#L1481
[A8]: ../../docs/architecture.md#L1587
[A81]: ../../docs/architecture.md#L1605
[A82]: ../../docs/architecture.md#L1629
[A83]: ../../docs/architecture.md#L1675
[A84]: ../../docs/architecture.md#L1688
[A9]: ../../docs/architecture.md#L1697
[A10]: ../../docs/architecture.md#L1730
[A11]: ../../docs/architecture.md#L1874
[A113]: ../../docs/architecture.md#L2092
[A13]: ../../docs/architecture.md#L2332
[A14]: ../../docs/architecture.md#L2344
[Aboard]: ../../docs/architecture.md#L2034
[Alog]: ../../docs/architecture-changelog.md#L1
[Arisk]: ../../docs/architecture.md#L2307
[R]: ../../docs/requirements.md#L1
[Rplat]: ../../docs/requirements.md#L28
[Rply]: ../../docs/requirements.md#L117
[Rgame]: ../../docs/requirements.md#L264
[Rrule]: ../../docs/requirements.md#L322
[Reng]: ../../docs/requirements.md#L424
[Rdata]: ../../docs/requirements.md#L492
[Relo]: ../../docs/requirements.md#L755
[Rui]: ../../docs/requirements.md#L811
[Rana]: ../../docs/requirements.md#L941
[Rcli]: ../../docs/requirements.md#L994
[Rif]: ../../docs/requirements.md#L1146
[Rreg]: ../../docs/requirements.md#L1292
[R58]: ../../docs/requirements.md#L616
[Rlog]: ../../docs/requirements-changelog.md#L184
[Dapp]: ../../docs/design/SDD-chess-app.md#L22
[Dapp12]: ../../docs/design/SDD-chess-app.md#L979
[Ddomain]: ../../docs/design/SDD-chess-domain.md#L41
[Dengine]: ../../docs/design/SDD-chess-engine.md#L36
[Drules]: ../../docs/design/SDD-chess-rules.md#L38
[Dstore]: ../../docs/design/SDD-chess-store.md#L19
[Drestore]: ../../docs/design/SDD-chess-store.md#L1443
[SWE]: ../../docs/engineering/SWE-001-engagement-profile.md#L1
[Test]: ../../docs/test-strategy.md#L1
[B21]: ../../.pm/B21-baseline-record-2026-12-06.md#L1
[DBreview]: ../../docs/engineering/review-cr58-registered-requirements.md#L1
