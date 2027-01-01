# Joshua — Claude Code Instructions

> **Core rule**: this file is **preferences, process, and procedures**, durable rules that change rarely. Volatile state (current version, port
> progress, test counts) lives in [`docs/development/state.md`](docs/development/state.md). Do not inline state here.

## Project Identity

**Joshua** (WarGames: "Shall we play a game?") — AI-native game manager and simulation runtime for AGNOS

- **Type**: Library (Cyrius), being ported from the Rust crate 0.2.0 as 1.0.0
- **License**: GPL-3.0-only
- **Language**: Cyrius. The toolchain is pinned in `cyrius.cyml` `[package].cyrius`
- **Version**: `VERSION` at the project root is the source of truth. Don't inline the number here
- **What is ported**: joshua 0.2.0 (tag `0.2.0`), frozen in `rust-old/`. It says *which* features there are. It is read, and never edited, built or run
- **What is right**: exact mathematics and cited sources, within one limit for every function ([0003](docs/adr/0003-one-error-limit.md))
- **Plan of record**: [`docs/development/joshua-port-plan.md`](docs/development/joshua-port-plan.md), with the decisions in [`docs/adr/`](docs/adr/)

## Consumers

Game developers, AI researchers, simulation users, kiran users, anyone needing AI NPC orchestration, headless simulation, or deterministic replay.

## Quick Start

```sh
cyrius deps                                # vendors lib/
cyrius build                               # build/joshua, which says where the port stands
cyrius test                                # tests/*.tcyr; also with --bounds, --aarch64 (qemu) and --win (wine)
bash scripts/gates.sh                      # every check there is; CI runs the same
```

## Development Process

### During the port: one phase at a time, in the plan's order (§5)

1. **Read** the phase in the plan, the Rust code it ports with its tests, the rows of [0002](docs/adr/0002-differences-from-rust.md) and the conflicts that concern it
2. **Decisions first**: what changes behaviour goes to the maintainer with both values, all questions of a phase together, before it is built
3. **The source of each right value** is written down before the function that has to give it
4. **The code, its tests and its benchmark**, with a fuzzer for whatever reads something from outside
5. **Cleanliness check** (below)
6. **Internal review** — performance, memory, security, throughput, correctness. Findings become tests
7. **Cleanliness check** — must be clean after review. If the review was heavy, go back to step 6
8. **Benchmarks** — prove the wins
9. **Documentation** — CHANGELOG, `state.md`, the plan's checkbox, a row in 0002 for each difference
10. **Stop**, with a summary of what was done and what was not, and a commit message for the maintainer

### P(-1): Hardening (before new features, and as 1.0.1 after the port)

0. Read roadmap, CHANGELOG, and open issues — know what was intended before auditing what was built
1. Test + benchmark sweep of existing code, and the cleanliness check
2. Baseline benchmarks
3. Internal deep review — gaps, optimizations, security, logging/errors, docs
4. External research — domain completeness, missing capabilities, best practices, world-class accuracy
5. Additional tests/benchmarks from findings, and the cleanliness check
6. Post-review benchmarks — prove the wins
7. Repeat if heavy

### Cleanliness check

```sh
bash scripts/gates.sh                      # everything
bash scripts/gates.sh hygiene elf          # some parts; the script lists them
python3 scripts/gates_faults.py            # if the gates were touched: plants faults and sees whether they are caught
```

Everything passes, without a warning, before a phase is called done. What was skipped is said.

### Task Sizing

- **Low/Medium effort**: Batch freely — multiple items per work loop cycle
- **Large effort**: Small bites only — break into sub-tasks, verify each before moving to the next. Never batch large items together
- **If unsure**: Treat it as large. Smaller bites are always safer than overcommitting

### Refactoring

- Refactor when the code tells you to — duplication, unclear boundaries, performance bottlenecks
- Never refactor speculatively. Wait for the third instance before extracting an abstraction
- Refactoring is part of the work, not a separate phase. If a review reveals structural issues, refactor before going on
- Every refactor must pass the same cleanliness + benchmark gates as new code

## Key Principles

- **Determinism is sacred** — same seed + same inputs = same outputs, always, and the same bits on every target. Every order is that of insertion or
  of an ID, never that of a hash table
- **Own the domain** — joshua IS the game manager vocabulary
- **Joshua is NOT a game engine** (that's kiran). It decides and remembers, kiran shows ([0004](docs/adr/0004-joshua-beside-kiran.md))
- **Never skip benchmarks.** Coverage is at least 80 %
- **Everything ports.** What doesn't has a written reason

## Porting rules

- **Accuracy wins a conflict**, with one limit for every function: 1 ulp of the exact result in the stored format, never raised
- **A golden value is never what Rust printed**, and no Rust goes into the tooling. An oracle shares no code with the port
- **Three targets at every milestone, with the same bits**: x86_64 ELF, x86_64 PE (wine) and aarch64 (qemu)
- **Video waits** until after 1.0.0, for drishti's v1 and the port of tarang (the maintainer, 2027-01-01)
- **A limit of the compiler is not a limit of joshua** (the maintainer, 2027-01-01). Write it down with the version it was measured on, work around it
  where that is possible, and look at it again when the pin moves. It never removes a feature for good
- **Never go around a dependency without talking to the maintainer first** (2027-01-01, [0005](docs/adr/0005-bayan-reads-and-writes-json.md)): no code of
  joshua's own in its place, no private functions of it, no stand-in, however small. It is used as it is, through its public calls
- **A gap or a bug in a dependency** gets an issue in `docs/development/issues/` of its repository, after a look at its newest version, and a row in the
  plan's §7. **The maintainer says when somebody is set to repair it**

## Cyrius rules

- **Names**: `joshua_*` functions, `Joshua*` structs, `_joshua_*` for what is private, `JOSHUA_*` constants
- **Enums are append-only** integers, never renumbered
- **`#must_use`** on all pure functions, and on whatever returns an error
- **No abort path in library code.** Whatever allocates can fail, and says so
- **Every type that is saved or sent** has a writer, a strict reader and a round-trip test. What the compiler generates to read JSON takes a missing
  field for 0, which is not strict
- **A file that says something joshua never writes is refused**, with an error that says what (the maintainer, 2027-01-01, D17). Each case goes
  into the register, without asking first
- No `src/` file includes another; the order is `[lib] modules` in `cyrius.cyml`. Optional parts are bundles of their own, and the core needs none
- A stdlib module joins the manifest with its first caller, a dependency in the phase that first needs it
- **No warnings**, not only no failures
- Test suites are named by topic, never by sequence

## DO NOT

- **Do not commit or push** — the user handles all git operations. This includes `git add` and anything else that stages
- **NEVER use `gh` CLI** — use `curl` to GitHub API only
- **Do not move the pin of cyrius**, or change `VERSION`, without the user's word
- **Do not edit `rust-old/`** — it is the frozen specification
- Do not modify `lib/` by hand (vendored by `cyrius deps`)
- Do not add unnecessary dependencies
- Do not break backward compatibility without a major version bump, once 1.0.0 is out
- Do not skip benchmarks before claiming performance improvements

## Documentation Structure

```
README.md, CHANGELOG.md, CLAUDE.md, CONTRIBUTING.md, SECURITY.md, CODE_OF_CONDUCT.md, LICENSE

docs/
  adr/NNNN-title.md                  — why something was decided (from template.md)
  architecture/NNN-title.md          — what is non-obvious about the code
  development/joshua-port-plan.md    — the plan of record
  development/state.md               — live state: each phase's status and checks
  development/roadmap.md             — completed, backlog, future, v1.0 criteria
  guides/                            — how to do something
  examples/                          — programs that run
```

## CHANGELOG Format

Follow [Keep a Changelog](https://keepachangelog.com/). Performance claims MUST include benchmark numbers. Breaking changes get a **Breaking** section
with migration guide.
