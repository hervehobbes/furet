# Mistakes

2026-12-04

Record here anything an agent got wrong and how it was caught, so it doesn't recur.

- 2026-09-20, lot 24 (GLM): added a second unit test mutating
  `FURET_DATA_DIR` via `set_var`/`remove_var` — unit tests run in parallel
  in one process, so the two tests' set/remove windows interleaved and
  `db_path()` sometimes read the real platform dir. Passed the first DoD
  and pre-push runs by scheduling luck; caught only by re-running the DoD
  after a later comment-only edit. Rule: no unit test mutates the process
  environment (since 2026-12-04): set `FURET_DATA_DIR` on a child `furet`
  process (integration tests), or call `resolve_data_dir`/`open_at` directly.
- 2026-09-27, lots 43–46 (GLM): the pasted DoD "raw output" was retyped
  four lots running — relabelled binaries, a malformed `test result` line,
  an appended "correction", and in lot 46 an invented binary hash
  (`explain-631fc2e8c71dfa4a1c46.exe` instead of the real
  `explain-631bc2e8c71dfa4d.exe`), even when the lot demanded a
  `Select-String` over a log file. The code was fine each time; caught by
  the reviewer re-running the DoD. Rule: paste tool output by copying it,
  never by retyping it; if a line cannot be pasted verbatim, say so. The
  reviewer's own DoD run remains the only accepted proof.
- 2026-09-27, lot 49 (GLM): same rule broken again the same day — the
  report's "before" block repeated the after log's timings (0.60s / 3.90s
  / 13.02s) instead of the real before log's (0.46s / 3.55s / 12.71s).
  Code and logs on disk were fine; caught by the architect reading both
  logs and confirmed by the reviewer's own DoD run. Rule unchanged: the
  reviewer's run is the proof, the executor's paste is not.
- 2026-10-03, lot 66 (GLM 5.3 Flash): the report's mutation-B block
  contained an edited line, `ok→FAILED (shown above as FAILED)`, instead
  of the raw test output. The code was fine; the reviewer's own rerun of
  the mutations was the proof. Rule unchanged: paste raw output by
  copying it, never annotate inside it — comments go outside the block.

- 2026-10-04, lot 69 (GLM 5.3 Flash): the report's DoD paste showed a
  retyped `Running tests\help.rs (… help-5d87f8d87c3c0c3f04.exe)` line —
  an 18-hex-char hash, while the real one is 16 (`help-5d87f8d87cf3a44a`)
  — while claiming every line was copied. Fifth occurrence (lots 43–46,
  49, 66, 69). Code fine; the reviewer's own DoD run was the proof. Rule:
  paste only lines copied from the log; never add `Running` lines from
  memory.

- 2026-10-04, lot 76 (GLM 5.3 Flash): two background brute-force
  searches for a distinguishing input (the second spawning hundreds of
  threads) saturated the CPU; Hervé had to reboot twice. The mutant was
  finally solved by analysis plus one verified input pair. Rule: helper
  searches run in the foreground, single-threaded, bounded (≤ 100 000
  inputs, `timeout 60`), outside the repo — see `MUTANTS.md`.

- 2026-09-20, SPEC 16 and SPEC 17 tests (executor not recorded):
  `typo_min_length_from_config_disables_short_typo_queries` and
  `a_failing_query_logs_an_error_line` asserted a failed query from
  `world.tree.path()`, which sits directly under the OS temp dir, so the
  disk fallback (`up = 1`) walked all of `%TEMP%`. A stray
  `rfk-gate-broken-dockerfile` there matched `tokoi` in stage 1 and
  blocked `git push` on 2026-10-27. The trap was known since lot 10
  (the isolated cwd at `tests/cli.rs:642`) but not applied to later
  tests. Rule: a CLI test that
  expects the fallback to find nothing runs from an isolated
  `world.tree/cwd`; a poisoned-`TMP` run of the suite finds the
  offenders.
- 2026-10-27, lots 87–90 (GLM 5.3 Flash, effort low): each "new entry at
  the top" of `JOURNAL.md` was inserted above the previous lot's entry,
  so all four landed below the hooks entry (6e3ecac), which has no lot
  number. The reviewer subagent (Claude) reported "at the top" three
  times without checking line 1; the architect caught it while reading
  lot 90's diff. Rule: "at the top" means line 1 of `JOURNAL.md`; the
  reviewer checks it with `head -2 JOURNAL.md`.
- 2026-10-27, lots 90–91 (GLM 5.3 Flash, effort low): the executor saved
  its scratch logs (`lot90-*.log`, `lot91-*.log`) in the user's home
  directory, outside the repo; nothing asked for them and nothing cleaned
  them up. Caught by the architect reading the reports. Rule: every lot
  prompt states that scratch and log files go under `target/` only.
- 2026-11-08, changelog template (agent: Claude subagent Haiku 5.5, default
  effort): `cliff.toml` wrote the `lot|relecture` skip filter as a basic
  TOML string with a single backslash, `\b`, which TOML reads as a
  backspace, so the filter never matched. Caught at review, fixed in the
  template. Rule: regex escapes in a TOML basic string need a double
  backslash.
- 2026-11-08, changelog baseline (agent: Claude subagent Haiku 5.5, default
  effort): a baseline tag `v0.4.2` was created on the build commit, against
  the spec, which has no start tag in furet. Caught at review, tag deleted,
  never pushed. Rule: a tag is only created by Hervé, per the spec.
- 2026-11-22, aligned `alias list` (agent: GLM 5.3, effort medium): while
  moving the CLI tests from tab-separated to aligned output, it dropped the
  "exactly three fields" assertion of
  `alias_add_defaults_to_the_current_directory`, although the prompt said
  to keep every assertion's meaning. Caught at review; fixed in bca9daf
  (GLM 5.3 Flash) with an exact-line assertion. Rule: a test adapted to a
  new format keeps one assertion per original assertion, or a stronger one.
