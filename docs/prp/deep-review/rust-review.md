# Phase 12, Sub-phase 4: the Rust best practices review

**Specialist:** Subagent 7, Rust programming, its official documentation and its guidelines
**Reviewed:** 2026-11-25, on branch `phase-12-deep-review`, from `9ee01d2` (Sub-phase 3 closed) to `4589c88`
**Prefix of the findings:** RST
**Inputs:** the [guideline](../final-deep-review-guideline.md), the [plan](../plans/phase-12-deep-review.plan.md), its [solution review](../solution-reviews/phase-12-deep-review.review.md), the [tracking file](deep_review_tracking.md), the [architecture review](architecture-review.md) and the [security review](security-review.md) with their commits, `AGENTS.md`, `CLAUDE.md`, the PRD (phase table, Phase 12, Decisions Log), the Phase 11a report's "After the housekeeping", and the code of every crate and tool.
**Follow-up (Sub-phase 9, 2026-12-04):** the owner's answer to Q8 (plan D14) and the correction of RST-18's counting tests, built from `1bb7ebe` to `c93b5df` by a new Rust specialist, since the first one's session had ended; each addition below is marked "(Sub-phase 9, 2026-12-04)"
**Follow-up (sign-off, 2026-12-16):** the CPU load's stop test, which CI's run at the sign-off push failed: its cause and its fix, `eee4082`, by a new Rust specialist, since the earlier ones' sessions had ended; each addition below is marked "(sign-off, 2026-12-16)"

## 1. Executive summary

OpenDeepCool's Rust is careful and idiomatic. The pure crates carry their rules in their types (newtypes for a mode, a rotation, a PCI address and an exact reading; only `odc-protocol` can build a report), every reading is computed in whole numbers, the threads meet through one-slot mailboxes, and the only `unsafe` code, in the GPU helper, is small, documented and sound. Not one `.unwrap()` is left outside the tests, and only four `#[allow]`s were in the code.

I found one Medium issue and eight Low ones that I fixed, and ten Low points that I measured, judged or left as recommendations (RST-01 to RST-19):

- **Fixed, each code fix with a test that failed before it:**
  - the service's panic hook gave its journal prefix to the first line of a panic only, so the message itself was logged at info, and `journalctl -p crit` and section 7 of `opendeepcool --report` lost it (RST-01, Medium);
  - a `READY=1` that systemd didn't get left no journal line, `sd_notify` couldn't be tested, and it changed a socket path that isn't UTF-8 (RST-02, the architecture review's ARC-11);
  - the engine's tick count, converted to `u32`, would have stopped the service after 2³² ticks, 13.6 years without a restart: the one count with such an end in the service's loop (RST-09, the security review's SEC-05 pattern);
  - the guard and CI never linted the settings app's eight display-test programs, about 4,200 lines (RST-03);
  - the workspace lints held only `unsafe_code`, and the GPU helper, the crate with `unsafe` code, inherited none of them (RST-04);
  - fourteen rustdoc warnings and one comment above the wrong function (RST-05);
  - shared dependencies named in each manifest, and zbus built with default features nothing uses: the shipped programs drop up to five crates, and the lock file three (RST-06, RST-07);
  - three lookups that only a bug could fail now can't fail (RST-08).
- **Judged and left, with the evidence:** the optional hardening of SEC-09 (RST-10); the 100 ms tick's allocations, measured at well under a microsecond (RST-12); the inventory of every panic, cast and unsafe block (RST-13, RST-14); the rest are notes (RST-11, RST-15 to RST-19).
- **For the owner:** one question, whether CI should build the documentation with warnings as errors (RST-19).

Ten commits of changes, each through the guard, and this report's. Every password-free check passes; the workspace has 765 tests, against 760 after Sub-phase 3. The renumbering of plan D6 is `48c8e38`.

**(Sub-phase 9, 2026-12-04)** The owner answered Q8 as the orchestrator recommended, in CI and in the commit guard (plan D14), and both are built: the guard's checks are now fmt, clippy, the documentation, the tests and the udev rules, and the documentation is built with warnings as errors, private items included, in CI's test job too (RST-19). The sound helper's three counting tests now count from the helper's first try, not from its start, so a PC slow to start can't fail them in the package's `check()` (RST-18). Two commits, each through the guard, and this addition's. The workspace has 795 tests (794 before; the guard's new test), and the package test passed 27 of 27.

## 2. Review scope

- **Idiom and API design:** the Rust API Guidelines' checklist, read for the crates' public types: naming, conversions, `Debug` and `Display`, `#[must_use]`, `#[non_exhaustive]`, builders and newtypes; visibility and module structure; the rustdoc comments, built with `cargo doc`.
- **Error handling:** the error types and their `Display`, propagation with `?`; every `unwrap`, `expect`, `panic!`, `unreachable!`, assertion and index in code that isn't a test, sorted into those proven impossible and those that can be reached (`panic = "abort"`).
- **`unsafe`:** `odc-gpu-rank`'s `ffi.rs` and generated `bindings.rs`, against the Rustonomicon and the standard library's rules on provenance.
- **Numbers and conversions:** every `as` cast, `try_from`, the floats of the spectrum, overflow and division on readings, counters and times (SEC-05's lead).
- **Concurrency:** channels, `Arc` and `Mutex`, poisoning under `panic = "abort"`, blocking calls on zbus's executor, timers, `Send` and `Sync`.
- **The hot path:** the 100 ms tick, its allocations and formatting, measured.
- **Lints and configuration:** `[workspace.lints]`, a survey of about 130 candidate lints (rustc and Clippy), judged one by one; `[workspace.dependencies]`; the dependencies' default features; the profiles; the edition 2024 idioms.
- **Tests:** organisation, proptest, determinism, helpers, doc tests.
- **The leads:** ARC-11 (`sd_notify`), SEC-09 (check, then open), SEC-05 (the overflow pattern), and plan D6 (`Cargo.toml`'s comment).

Out of scope, and left to the specialists after me: the PKGBUILD and the units (Sub-phase 5), code structure and duplication (6), the app's look (7). The toolchain stays at the pinned 1.99 (plan D8). The leads that Phase 11a's housekeeping left undone on purpose (the fakes behind features, typed errors where nothing matches on the text, splitting the large files) were read first, and none is proposed again.

## 3. Current implementation assessment

### Idiom and API design

- **Types carry the rules.** `Mode`, `Rotation`, `Pose`, `PciAddr` and `Exact` are newtypes with private fields and checked constructors (C-NEWTYPE); `Report` can't be built from bytes (`compile_fail` doc tests); `Metric::index`, `Unavailable::kind` and the `From` conversions between the settings', the wire's and the renderer's enums are exhaustive matches, so a new variant fails to compile where it must be handled. That is why `#[non_exhaustive]` would be wrong here: on an unpublished crate it would only add wildcard arms that hide a new variant (RST-17).
- **Conversions** use the standard traits: `From` between the three enum families, `FromStr` and `Display` for `PciAddr`, `TryFrom` for the numbers (C-CONV-TRAITS).
- **Errors:** `DecodeError`, `StateError`, `Refusal` and `Ended` implement `Display` and, where they are errors, `std::error::Error` (C-GOOD-ERR). Most other errors are `String`s with one readable line; Phase 11a chose to keep them, since nothing matches on the text.
- **Documentation:** module comments say what each file is for and cite the spec; `# Errors`, `# Panics` and `# Safety` sections are common (C-FAILURE). `cargo doc` gave 14 warnings (RST-05).
- **Debuggability:** the value types implement `Debug`; about 150 service and app types don't (`missing_debug_implementations`), which C-DEBUG asks of published crates; these aren't (RST-17).

### Error handling and panics

- `?` carries errors everywhere; the binaries turn them into one journal line and an exit code.
- **No `.unwrap()` outside the tests.** The code uses `expect` with the reason it can't fail. I listed every panicking call in the shipped crates' code outside tests (section 6): 54 sites. Ten are in the fakes the tests use, one is the architecture review's ARC-05 (a lost bus ends the service, Q2), and every other one is impossible by construction: a table, a constant, a private field, or one invariant across the D-Bus side and the engine (`Apply::asked` with Refresh or another GPU), which the D-Bus tests drive. One more was reachable by time alone: the tick count (RST-09, fixed). Three that the types could carry, I made impossible (RST-08).
- **String slicing** (`&s[a..b]`), which panics off a character boundary: the three sites in shipped code slice after an ASCII character or a whole character, so all are safe.

### `unsafe`

Only `odc-gpu-rank` has any: `ffi.rs` (the three DRM requests and CUDA's five functions) and the generated `bindings.rs` (bindgen's zeroed `Default` impls, sound for structures of integers). I checked each block:

- every request number is built from the structure it carries (`Request<T>`, `libc::_IOW`/`_IOWR` with `size_of::<T>()`), so a call can't pass another type;
- every address handed to the kernel comes from `expose_provenance` on a local whose Rust borrow has ended, the documented way to hand memory to an interface that takes addresses as integers (std::ptr, Exposed Provenance); the locals are read only after the call;
- the two-step queries cap the answer at 64 KiB and size the buffer from the kernel's first answer; xe refuses any other size and i915 never writes more than the item's length, and a negative length is the kernel's error;
- CUDA's prototypes match NVIDIA's Driver API documentation, the library outlives the copied function pointers (`Cuda` keeps it), and it is loaded only for a GPU on NVIDIA's driver.

I found nothing unsound, as the security review did. Every block had its `// SAFETY:` comment; Clippy now requires it (RST-04, RST-14).

### Numbers and conversions

- Readings are fractions of whole numbers, compared and rounded in `i128`; counters that go back start a new interval; the energy counter's wrap is checked since SEC-05. I found no other operation on a reading, a counter or a time that a strange input can make overflow, underflow or divide by zero. The one bound left in the service's loop was the tick count's `u32` (RST-09).
- About 25 `as` casts in shipped code: widenings, saturating float-to-integer casts after a clamp, and constants. All are safe. `overflow-checks = true` doesn't cover `as`, which never panics, so I weighed Clippy's cast lints; they would need about 170 annotations, mostly in the oracle's and the tests' float math, so I left them (RST-13).
- The spectrum's floats stay finite: samples are sanitised to ±1 before the FFT, `log10(0)` gives −∞, which the clamp turns into 0, and `NaN` can't reach a level that is drawn.

### Concurrency

The threads meet through one-slot mailboxes (`Slot`, a `Mutex` with a `Condvar` and `wait_timeout_while`), a status `RwLock` with one writer per field, and the pulse, a mutex of wakers that bridges the plain threads and the D-Bus side's executor. Every lock recovers a poisoned mutex with `into_inner`, which under `panic = "abort"` can't happen in the shipped programs. The architecture review checked the lock order; I found no lock held across an `.await` (zbus's interface futures must be `Send`, which a held `std` guard would break). The D-Bus side writes the settings file, `fsync` included, on its executor thread: a slow disk delays other D-Bus calls, never a frame, by design (RST-15).

### The hot path

I measured one engine tick in a release build: 0.23 to 0.40 µs in a value mode, 7.2 µs in mode 13 with its FFT, and 0.15 to 0.84 µs for the status update after it. The tick does allocate (the value's picture, the availability's strings), even when it draws the same picture again, but at ten ticks a second that is under 0.001 % of one core, against the service's measured 0.17 %. No change is justified (RST-12).

### Lints and configuration

- The workspace's edition 2024 idioms are in use: let-chains, `is_none_or`, `is_multiple_of`, `as_chunks`, `Option::insert`.
- `[workspace.lints]` held only `unsafe_code = "forbid"`, and `odc-gpu-rank`, which relaxes it to `deny`, inherited nothing (RST-04).
- `[workspace.dependencies]` held only proptest (RST-06), and zbus was built with features nothing uses (RST-07).
- **Profiles:** `panic = "abort"` and `overflow-checks = true` in release are the owner's (Phase 7 and Phase 11); the two dev-profile optimisations are justified in their comments. LTO and a single codegen unit would buy little for a service at 0.17 % of one core; build flags are the Arch specialist's.

### Tests

Four layers, fakes at every seam, `CARGO_TARGET_TMPDIR` or short temporary folders for scratch files (a socket's path is at most 107 bytes, which the testkit learned in makepkg's build folder), proptest for the frame and value laws, and `compile_fail` doc tests for the report's privacy. A few integration tests wait real time (RST-18).

## 4. Identified issues and weaknesses

1. A panic's message reached the journal at info, not at critical priority (RST-01).
2. A failed `READY=1` was silent, and `sd_notify` couldn't be tested (RST-02).
3. The app's display tests were never linted (RST-03).
4. The workspace lints were minimal, and the crate with `unsafe` code had none (RST-04).
5. The documentation comments had rustdoc warnings (RST-05).
6. Shared dependencies were named in every manifest, and zbus carried unused default features (RST-06, RST-07).
7. Three lookups relied on `expect` where the types could carry the proof (RST-08).
8. The tick count could end the service after 13.6 years (RST-09).
9. Judged or measured, and left: SEC-09 (RST-10), the helpers' panic lines (RST-11), the tick's allocations (RST-12), casts (RST-13), `unsafe` (RST-14), concurrency (RST-15), hash order in a dev call (RST-16), API notes (RST-17), tests (RST-18), documentation in CI (RST-19).

## 5. Findings by severity

### Critical

None.

### High

None.

### Medium

#### RST-01: The panic hook gave the critical prefix to a panic's first line only

- **Evidence:** `abort_on_panic` wrote `eprintln!("<2>{info}")` (`crates/odc-service/src/runtime.rs:604` at `9ee01d2`). The standard library's `Display` for `PanicHookInfo` writes `panicked at <file>:<line>:<column>:`, a newline, then the message (`library/std/src/panic.rs:199–208` of the pinned toolchain, 1.99.1). journald reads a `<N>` prefix per line (sd-daemon(3)), and the service's own journal writer prefixes every line for that reason (`log.rs`, "Every line carries its own prefix; a line without one is logged as info"). The bug report's section 7 asks `journalctl -b -p warning` (`docs/spec/report.md:22`). The panic test checked only that the output started with `<2>`.
- **Effect:** after a crash, `journalctl -p crit` showed where the panic happened but not its message, and so did section 7 of `opendeepcool --report`, the section kept for "the lines that matter" in a long session. The message stayed in section 5 only while it was among the last 100 lines.
- **Recommendation:** write the panic through the journal writer the service already has.
- **Done:** fixed in `5ab1ecd`: the hook calls `Stderr.write(Priority::Critical, …)`, the first use of the `Critical` priority the log module defined. The panic test now requires every line of the child's output to start with `<2>`; it failed before the fix on the line `a renderer that panics`.

### Low

#### RST-02: A `READY=1` that systemd didn't get left no journal line (ARC-11)

- **Evidence:** `crates/odc-service/src/main.rs:112` at `9ee01d2` dropped `sd_notify("READY=1")`'s result; `sd_notify` returns `Ok` without `$NOTIFY_SOCKET` (`runtime.rs:584`), so an error means systemd named a socket and the message didn't reach it. systemd.service(5): a `Type=notify` service is started once it sends `READY=1`, and one that doesn't within `TimeoutStartSec=` "will be considered failed and will be shut down again". `sd_notify` read `$NOTIFY_SOCKET` itself, which a test can't set without `unsafe` (Rust 2024's `std::env::set_var`). It also made the address with `to_string_lossy` (`runtime.rs:588`), which changes a path that isn't UTF-8; sd_notify(3) takes the socket's name as it is.
- **Effect:** a failed notification ended in a timeout, with nothing in the journal about why; and a socket under a non-UTF-8 path could never be reached.
- **Done:** fixed in `a4204aa`. `notify_socket()` reads the variable, `sd_notify_to(socket, message)` sends to a socket it is given, its bytes taken as they are, and `notify_ready()` writes an error line when `READY=1` can't be sent. The new `tests/notify.rs` sends to a path, to a path that isn't UTF-8, and to a name in the abstract namespace, and checks the journal line for a socket no one reads; the non-UTF-8 case failed on the lossy conversion (`ENOENT`). Whether the service should also exit then is the owner's question Q2; nothing else changed. `WATCHDOG=1` and `STOPPING=1` stay silent on failure, as before: one a second would flood the journal, and the other comes while the service stops anyway.

#### RST-03: The app's display tests were never linted

- **Evidence:** the guard and CI ran `cargo clippy --workspace --all-targets -- -D warnings` (`tools/guard/src/main.rs:133–144`, `.github/workflows/ci.yml:30` at `9ee01d2`). `--all-targets` leaves out the targets whose `required-features` aren't on: the app's eight test programs that need `weston-tests` (`crates/odc-app/Cargo.toml`), 4,174 lines, 4,554 with their shared module.
- **Effect:** they lint clean today, but nothing kept them so; a warning there would reach `main` unnoticed.
- **Done:** fixed in `ed87eec`: the guard, CI, AGENTS.md and the README run clippy with `--all-features`. The targets only compile, so no display is needed; the feature only adds test targets. CI's run of the change waits for the sign-off push.

#### RST-04: The workspace lints held only `unsafe_code`, and the GPU helper inherited none

- **Evidence:** `Cargo.toml:15–16` at `9ee01d2`; `crates/odc-gpu-rank/Cargo.toml:18–20` had its own `[lints.rust] unsafe_code = "deny"` and no `workspace = true`, because Cargo refuses `lints.workspace = true` beside a lint of the crate's own ("cannot override `workspace.lints` in `lints`", tried with cargo 1.99.1). I surveyed about 130 lints over the whole workspace with every target and feature (section 6) and judged each on its own; Clippy warns against enabling the restriction group as a whole (`blanket_clippy_restriction_lints`).
- **Recommendation and done:** fixed in `c914acd`. The workspace now asks for:
  - `clippy::undocumented_unsafe_blocks`: a `// SAFETY:` comment on every `unsafe` block; the helper had one everywhere, and a planted missing comment now fails;
  - `clippy::allow_attributes_without_reason`: a reason on every `#[allow]` or `#[expect]` (the Rust Reference, lint reasons); the four allows got reasons, and two became `#[expect]`, which warns once the lint no longer fires;
  - `clippy::dbg_macro`, `todo`, `unimplemented`: none in the code; under `panic = "abort"` the last two would stop a program;
  - `clippy::return_self_not_must_use`: seven methods that return a new value and leave their own alone, such as `Frame::rotated`, `Rotation::next`, `Values::with` and `Apply::then`, are `#[must_use]`;
  - `clippy::clone_on_ref_ptr`: `Rc::clone(&x)`, `Arc::clone(&x)` and `Weak::clone(&x)` written out, the Rust Book's convention, which the code followed but in four places;
  - `rust_2018_idioms`: already followed.

  `odc-gpu-rank` repeats the list, and the new `tests/lints.rs` requires it to equal the workspace's but for `unsafe_code`; a planted difference made it fail. The generated `bindings.rs` is exempt from the comment and reason lints, with a reason on its `mod` line, since bindgen writes it.

  Not adopted, each with its reason: the cast lints (RST-13); `unwrap_used` (no `.unwrap()` is left outside tests, and the tests may use it); `unreachable_pub` (832 hits on binaries' internal items); `missing_debug_implementations` (RST-17); `missing_errors_doc` and `missing_panics_doc` (172 and 58, mostly in dev-only crates); `indexing_slicing` and `arithmetic_side_effects` (over 1,000 each, and overflow checks already stop an overflow); `suboptimal_flops` (a `mul_add` would change the spectrum's floats, and so its frames).

#### RST-05: Fourteen rustdoc warnings, and one comment above the wrong function

- **Evidence:** `cargo doc --workspace --no-deps --document-private-items` at `9ee01d2`: a link to `Readings::restart_intervals`, which `odc-metrics` can't see since the crate split (`crates/odc-metrics/src/lib.rs:127`); a link to `choice`, `theme_choice` since Phase 11a (`ui/window/follow.rs:150`); three public comments linking to private constants (`odc-app/src/model.rs:44`, `odc-manifest/src/lib.rs:101`, `odc-e2e/src/plays.rs:366`); `<GPU>` and `<group>` read as HTML tags (`model.rs:377`, `ui/display_page.rs:49`); the spectrum formulas' `X[k]` and `x[n]` read as links (`odc-render/src/spectrum.rs:19`, `tools/oracle/src/spectrum.rs:38`); two redundant link targets. In `crates/odc-service/src/dbus.rs:534`, `check_watchers`' comment stood above `add_watch`, after a move.
- **Done:** fixed in `f8d284c`: comments only. `cargo doc` now builds with no warning, public or private. Nothing builds the documentation in CI (RST-19).

#### RST-06: Each shared dependency was named in every manifest

- **Evidence:** zbus in six manifests, rustix in five, toml and futures-core in four each, every one with the same version; `[workspace.dependencies]` named proptest only (`Cargo.toml` at `9ee01d2`).
- **Done:** fixed in `303a09c`: the workspace names them, and each member inherits them with the features it adds (the Cargo Book, Workspaces). `Cargo.lock` didn't change, and `cargo tree -e features` resolves the same features for the workspace and for each of the five shipped programs, compared before and after.

#### RST-07: zbus was built with default features nothing uses

- **Evidence:** zbus 6.2's defaults are `default-rt`, `proxy`, `service`, `object-manager` and `tracing` (its `Cargo.toml`). No member installs a tracing subscriber, and without the feature zbus's logging compiles to nothing ("Nothing is evaluated at runtime", its `src/log.rs`); no member registers an `ObjectManager`, which the `object-manager` feature only provides (`src/fdo/object_manager.rs`).
- **Done:** fixed in `69f7463`. The workspace asks for `default-rt` and `proxy`, and the three members that serve an interface add `service`. Each shipped program's packages, counted with `cargo tree -e normal` as the architecture review counted them: the service 69 → 65, the app 88 → 83, the sound helper 35 → 30, the GPU helper and the boot switch unchanged at 23 and 1. They lose `tracing`, `tracing-core`, `tracing-attributes` and `once_cell`, and the app and the sound helper no longer build `syn` 2 at all. `Cargo.lock` lost `tokio`, `mio` and `wasi` (216 → 213 packages); the package's `cargo fetch --locked --target host-tuple` fetches "all of the … registry dependencies" the lock lists for the host (the Cargo Book), so `tokio` and `mio` are no longer downloaded. `deny.toml`'s reason for `syn` 2 now says that only zbus 5, under the dev-only AT-SPI driver, still builds `tracing-attributes`.

#### RST-08: Three lookups relied on `expect` where the types could carry the proof

- **Evidence:** `odc-render`'s `index()` searched `Metric::ALL` with `expect("Metric::ALL holds every metric")` (`crates/odc-render/src/lib.rs:78–83`), a copy of `Metric::index` that `odc-metrics` gained in Phase 11a, run for every value of every tick; `Lp360::try_show` took its connection with `expect("a connection")` after making sure it had one (`crates/odc-device/src/lp360.rs:91`); the app's Display page turned each tile's `Mode` into its number and back with `expect("a mode")` (`crates/odc-app/src/ui/display_page.rs:346`).
- **Done:** fixed in `d2951ad`: `Metric::index`, `Option::insert`, and the `Mode` kept. Behaviour unchanged; the render crate's local differential tests pass.

#### RST-09: The engine's tick count would have stopped the service after 2³² ticks

- **Evidence:** `let deadline = start + TICK * u32::try_from(next).expect("ticks within u32")` (`crates/odc-service/src/runtime.rs:250` at `9ee01d2`): after 4,294,967,296 ticks of 100 ms, 13.6 years, the `expect` ends the service, which `panic = "abort"` makes a core dump and a restart. It was the only count in the service's loop with such an end; I looked for SEC-05's pattern in every other operation on readings, counters and times (section 3).
- **Effect:** none in practice (the package's upgrade hook restarts the service at each upgrade), but the bound was arbitrary and cost nothing to remove.
- **Done:** fixed in `4589c88`: `due_at()` counts the deadline in nanoseconds as a `u128`, through `Duration::from_nanos_u128` (stable since Rust 1.93), which a `u64` of ticks can't overflow, and gives the same deadline for every tick before. A new test of tick 2³² panicked on the old arithmetic.

#### RST-10: SEC-09, the state files checked by path, then opened by path: judged, left

- **Evidence:** `crates/odc-service/src/settings.rs:444–459` and `crates/odc-sensors/src/gpu.rs:402–416` call `symlink_metadata`, then `read_to_string`. The security review offered `O_NOFOLLOW | O_NONBLOCK`, the opened file's metadata, and a read of at most the limit plus one. open(2): with `O_NOFOLLOW` a link as the last component fails with `ELOOP`; `O_NONBLOCK` has no effect on a regular file; fifo(7): a non-blocking open for reading succeeds with no writer. The GPU helper already checks its render node on the opened file (`drivers.rs:74–89`).
- **Judgement:** the hardening is sound and keeps every refusal the entry-points table names, if `ELOOP` maps to "not a plain file". But only the service's own account can write the 0700 folder, so the race is with itself, and `odc-sensors` would need a new direct dependency (`libc` or `rustix`) for the flags. Not worth it while no other account can write the folder; worth doing if one ever can.
- **Done:** not changed; a note.

#### RST-11: The helpers' panic messages also go to the journal at info

- **Evidence:** `opendeepcool-audio`, `odc-gpu-rank` and `opendeepcool-boot` set no panic hook; under `panic = "abort"` the default hook prints `thread 'main' panicked at …:`, the message and a backtrace note, none with a `<N>` prefix.
- **Effect:** as in RST-01, a helper's panic is missing from the report's warnings section (it lists the sound helper's warnings too).
- **Recommendation:** a hook like the service's in each, which belongs with ARC-13's question of the three programs' own journal writers (Sub-phase 6). Not changed: it is new behaviour in three more crates, and the clean-code review may give them one writer first.

#### RST-12: The tick allocates even when it draws the same picture again: measured, left

- **Evidence:** `Engine::tick` builds the value's picture every tick (`engine.rs:306`), used only on a reset or a change, and `Status::from_engine` rebuilds the availability, a string for each unavailable mode, every tick (`status.rs:98`). Measured with a temporary release-build test, deleted afterwards: 0.23–0.40 µs a tick in modes 1 and 4, 7.2 µs in mode 13 (the FFT), and 0.15–0.84 µs for the status.
- **Done:** not changed: at ten ticks a second it is under 0.001 % of one core, and the service's whole cost was 0.17 % at Phase 11a's baseline.

#### RST-13: Every panic and every cast in shipped code: inventory

- **Evidence:** section 6 lists the 54 panicking calls left in the shipped crates' code outside tests, and the casts.
- **Done:** a note. Every panicking call is impossible by construction or by the one cross-module invariant named in section 3, except ARC-05's on purpose (Q2) and the fakes'. Every cast is safe. Clippy's cast lints were not adopted: about 170 annotations, mostly in float math where `as` is the saturating conversion meant; I reviewed the casts by hand instead, and a cast on a reading's path should get `try_from`.

#### RST-14: The `unsafe` code is sound and fully documented

- **Done:** a note (section 3); the lint of RST-04 now keeps every block documented.

#### RST-15: The D-Bus side writes the settings on its executor thread

- **Evidence:** `Shared::save` stores the file (a write, `fsync`, a rename and the folder's `fsync`) inside the async methods that zbus runs on the `dbus` thread (`dbus.rs:242`).
- **Effect:** a slow disk delays the next D-Bus calls by the write's time; frames never wait, since the engine runs apart. The settings lock is held across the write on purpose, so no attach slips in between.
- **Done:** a note; by design.

#### RST-16: A dev call reports its first bad argument in hash order

- **Evidence:** `overridden()` checks the `values` and `unavailable` maps in their `HashMap` order (`dbus.rs:711`, `:716`; Clippy's `iter_over_hash_type`).
- **Effect:** with two bad names, which one `OverrideReadings` names can differ between runs; the call is the dev interface's, and its tests pass one bad name at a time.
- **Done:** a note.

#### RST-17: API notes for unpublished crates

- `#[non_exhaustive]` is deliberately absent: the exhaustive matches are the project's compile-time checklists (`Unavailable::kind`, the `From` conversions, `STATE_KEYS`).
- About 150 public types lack `Debug` (C-DEBUG); adding it would mean `Debug` for zbus proxies and GTK widgets too. Not worth it for crates that aren't published.
- `Running` and `Side` join their threads in `Drop`, and offer `stop(self)` too (C-DTOR-BLOCK).
- The fakes compiled into the product crates (`pub mod fake`) stay, as Phase 11a decided.

#### RST-18: Tests

- A few integration tests wait real time to show that something does not happen: the sound helper's, up to 2.5 s (`crates/odc-audio/tests/helper.rs:559`), the service's audio and the app's harness. They pass here at every guard run; on a much slower runner, a wait could be too short. Left, with the owner's wide-ceilings rule in mind.
- proptest runs with random seeds; its properties hold for every input, so a failure would be a real bug, and the app's regressions file is committed, as proptest advises.
- Doc tests: the two `compile_fail` ones that prove a report can't be forged.
- **Done (Sub-phase 9, 2026-12-04): the sound helper's counting tests,** fixed in `c93b5df`. This is the correction of the Sub-phase 9 assessment (the code review's Appendix A), under the owner's rule for test margins (2026-11-17: about sixty times the measured figure, so that slower PCs pass).
  - Three tests in `crates/odc-audio/tests/helper.rs` counted in a fixed window that began with the helper's start:
    - `a_refused_attach_is_logged_once_and_tried_again_only_on_a_change_or_the_timer`: 5 to 10 tries in 2.5 s;
    - `a_recorder_that_fails_at_once_is_started_again_only_after_the_timer`: 3 to 5 starts in 1.7 s;
    - `a_missing_pw_record_is_logged_once`: at least 3 tries in 1.5 s.

    A start later than about 1.1 to 1.4 s left too few tries or starts in the window, and the PKGBUILD's `check()` runs these tests on users' PCs.
  - The fake service now keeps the time of each `AttachAudio()`, the helper's tries, and each window opens at the first. `first_try` waits up to 3 s for it (`FIRST_TRY`). The first test counts the tries in the window by their times; the second counts the starts, each just after its try, and the third the tries, at the window's end, as before. The windows, the bounds and the single log lines are unchanged.
  - A floor now depends only on how long each try takes beyond the timer's wait. Measured here, that is 0.5 to 0.7 ms for a refused try, 2.0 to 2.6 ms for a start that fails, and 0.7 to 1.0 ms for a try with no `pw-record`. The room per try is 350, 550 and 600 ms, so at least 210 times those figures. A slow PC can't reach an upper bound: a try can't come before the timer allows it, and the first test counts by the tries' times.
  - Measured today, the helper's start took 1.5 to 2.1 ms. So the old floors had held here up to roughly 500 to 900 times the start, where the code review estimated about twenty times. Either way, the start no longer counts.
  - With `Watch()` answered 1.5 s late on purpose, the old counting failed all three and the new passed (section 6). Then `cargo test -p odc-audio --test helper` passed five times in a row, 11 of 11 each.
  - The file's other waits, measured the same way, keep far more than sixty times their figures, so none changed (section 9).

#### RST-19: Nothing builds the documentation in CI

- **Evidence:** CI and the guard build, test, lint and format, but don't run `cargo doc` (`.github/workflows/ci.yml`); RST-05's warnings had built up unseen. rustdoc's lints (`broken_intra_doc_links` and the others) warn by default, and only `cargo doc` runs them.
- **Recommendation:** a question for the owner (below), since it adds a check: `cargo doc --workspace --no-deps` with `RUSTDOCFLAGS="-D warnings"` in CI's test job, at the sign-off, with Q7's CI changes. It takes about 2 s on a warm build.
- **Done (Sub-phase 9, 2026-12-04):** fixed in `aee95b5`, as the owner answered on 2026-12-04 (plan D14, Q8: the documentation built with warnings as errors, in CI and in the commit guard). My recommendation had been CI alone; the owner took the orchestrator's, both. The code review's CRV-06 was the new evidence: the phase twice produced a public documentation link to a private item, and the one committed in `47dd9be` passed the guard.
  - **The guard** runs `cargo doc --workspace --no-deps --document-private-items` between clippy and the tests, for the same commits as its other checks. A failure is named with the command to type again: `RUSTDOCFLAGS="-D warnings" cargo doc …`. On this PC it took:
    - 0.08 s on a warm tree with nothing changed;
    - 0.8 s after a change to the guard alone;
    - 8.2 to 8.6 s after a change to `odc-metrics` or `odc-ipc`, which most crates use;
    - 13.5 to 13.8 s to document the whole workspace again.
  - **Private items are included, at no extra cost.** Documenting every crate again, the public build took 13.6 s and the private one 13.8 s; warm, each took 75 ms. In five planted cases the private build failed on every fault the public one failed on, and on two more: a broken link and an unclosed HTML tag in a private item's comment (section 6). Running both would document everything twice at each commit, since the flag changes what Cargo fingerprints.
  - **How `-D warnings` reaches rustdoc.** I checked each candidate in Cargo's and rustdoc's documentation, and tried each on this PC with cargo 1.99.1:
    - **`RUSTDOCFLAGS`, given to the documentation's cargo alone. This is the one used.**
      - Cargo passes it to "all `rustdoc` invocations that Cargo performs" (the Cargo Book, Environment variables). `-D warnings` denies every lint that warns, including those a later rustdoc adds.
      - Set for the guard's whole run, it would also reach `cargo test`'s doctests. With it, their `rustdoc --test` carried `-D warnings`, so a warning in a documentation example would fail the tests' check.
      - Nothing was rebuilt for it: every crate stayed "Fresh", and doctests are compiled at each run anyway. So the brief's "would make cargo rebuild them" didn't show here.
    - **`CARGO_ENCODED_RUSTDOCFLAGS`** is the first of four sources Cargo checks for rustdoc's flags, and the first one that is set is used (the Cargo Book, `build.rustdocflags`). An empty one turned a broken link back into a warning, so the guard removes it from that one cargo.
    - **`[lints.rustdoc]`, in each manifest or the workspace's: not used.**
      - Cargo gives the `[lints]` table to rustc as well as to rustdoc: `--warn=clippy::…` was on `rustc`'s command line for `cargo check`, and on the doctests' `rustdoc --test`. So it would change the command line of every check and of the package's build. A scratch crate given `[lints.rustdoc] broken_intra_doc_links = "deny"` turned "Dirty … the profile configuration changed" for `cargo check`, and rustc compiled it again, so every member would be rebuilt once.
      - It names lints one by one, so a lint that a later rustdoc adds would stay a warning. The group `rustdoc::all` also turns on the lints that are allowed by default, such as `missing_crate_level_docs`, `private_doc_tests` and `unescaped_backticks` (the rustdoc book, Lints).
      - `odc-gpu-rank` would also need the copy its lints test requires (RST-04).
    - **The workspace lints with `warnings = "deny"`: not used.** They reach rustc too, so every warning of every build, the PKGBUILD's included, would become an error, and a newer compiler's new warning would stop a user's build.
    - **`cargo doc --config 'build.rustdocflags=["-D", "warnings"]'`, a cargo flag in place of a variable: not used.** `build.rustdocflags` is the last of the four sources, so a `RUSTDOCFLAGS` or `CARGO_ENCODED_RUSTDOCFLAGS` in a developer's environment would silently replace it.
    - **The owner's rule that options are flags, never environment variables,** covers OpenDeepCool's own programs. `RUSTDOCFLAGS` is Cargo's own interface for rustdoc's flags across a workspace (`cargo rustdoc` passes its flags to one package only). The guard takes no new option: the check always runs.
  - **CI** runs the same build in its test job, after clippy: `cargo doc --locked …`, with `RUSTDOCFLAGS` in that step's own `env`, which GitHub applies only while that step runs (GitHub Docs, workflow syntax). A job of its own would install the packages and build every dependency again. The security specialist's `--locked` for every other cargo command comes with Q7. CI's run of the new step waits for the sign-off push, as RST-03's did.
  - **The proof** is a new guard test, `a_broken_link_in_a_private_item_s_documentation_is_refused_at_commit`.
    - In a throwaway repository, it commits a tiny crate whose private function's comment links to an item that doesn't exist, with an empty `CARGO_ENCODED_RUSTDOCFLAGS` in the environment. The commit is refused with the documentation check's line and rustdoc's "unresolved link to `three`". With the link mended, that check passes.
    - Its cargo is the toolchain's own, beside the cargo that built the test, so rustup's settings aren't needed.
    - It asserts only on the documentation check, so a toolchain without rustfmt or clippy runs it too.
    - Each of four plants of a weaker guard made it fail (section 6). It also passed inside the package's `check()`, in the package test's clean root.
  - **The documents:** AGENTS.md's Commands (149 lines), the README's Development section and the PRD's Enforcement passage (How Agents Work on This Project) name the check. The PRD's Testing Strategy lists the test layers and when they run, not the guard's checks, so it stays as it is.

## 6. Evidence

- **Each fix's test failed before its fix:**
  - RST-01: `tests/panic.rs` with the new check, on the old hook: "every line of the panic at critical priority, not "a renderer that panics"".
  - RST-02: `tests/notify.rs` with `sd_notify_to` built the old way, through `to_string_lossy`: the non-UTF-8 path failed with `NotFound`.
  - RST-09: `ticks_stay_on_the_grid_past_two_to_the_32` with the old arithmetic panicked at "ticks within u32".
  - RST-04: `tests/lints.rs` failed with `todo` removed from the helper's list; a planted missing `SAFETY:` comment in `ffi.rs` failed clippy. Both plants were undone from saved copies, and `git status` showed only the intended files.
- **The lint survey:** `cargo clippy --workspace --all-targets --all-features --message-format=json` with about 130 candidate lints at `-W`, counted by lint; the hits quoted in RST-04 are its counts.
- **Features before and after RST-06:** `cargo tree --workspace -e features,normal,build,dev --no-dedupe`, and per shipped program, on an export of the commit before and on the change, the workspace's path normalised: identical.
- **Packages after RST-07:** `cargo tree -p <program> -e normal`, before and after (RST-07's counts); `Cargo.lock` 216 → 213 packages.
- **The tick's cost (RST-12):** a temporary test, run once with `cargo test --release` and deleted before any commit: 200,000 ticks for each case.
- **The panic inventory (RST-13):** the shipped crates' sources up to their `#[cfg(test)]` modules: 54 calls of `expect`, `panic!`, `unreachable!` or an assertion (none of `unwrap`), in `odc-protocol` 4, `odc-device` 8 (6 in `fake.rs`), `odc-sensors` 3 (all `fake.rs`), `odc-render` 13, `odc-ipc` 1, `odc-service` 12, `odc-gpu-rank` 1 (`fake.rs`), `odc-app` 12; `odc-boot`, `odc-audio` and `odc-metrics` have none.
- **Casts in shipped code:** `odc-render`'s spectrum (float to `usize` and `u8` after a clamp or a `round`), the two `SIZE as i32` constants, `odc-gpu-rank`'s `usize`/`u32` widenings and `size_of` values, `Metric as usize`, `Priority as u8`, and the app's pixel math (`round().clamp()` before `as`); none can truncate a value that matters.
- **The PanicHookInfo format:** the pinned toolchain's `library/std/src/panic.rs`, lines 199–208.
- **Cargo's refusal:** a two-crate workspace in my scratch folder, `cargo metadata`: "cannot override `workspace.lints` in `lints`, either remove the overrides or `lints.workspace = true` and manually specify the lints".
- **(Sub-phase 9, 2026-12-04) The guard's new test against four plants** in `tools/guard/src/main.rs`. Each ran on its own; the fixed file was saved, then put back after each, and its SHA-256 compared. The plants were:
  - no documentation check;
  - the check without `--document-private-items`;
  - the check without `RUSTDOCFLAGS`;
  - the check that kept the developer's `CARGO_ENCODED_RUSTDOCFLAGS`.

  Each made the test fail with "accepted, expected "blocked: doc: …"".
- **(Sub-phase 9) Private items, five planted cases** in a scratch crate, each built with and without `--document-private-items`, with warnings as errors:
  - a broken link in a public item's comment, and a public item's link to a private one, failed both builds;
  - a broken link and an unclosed HTML tag in a private item's comment failed the private build only;
  - a crate whose links all resolve passed both.
- **(Sub-phase 9) Where the flags go**, with cargo 1.99.1, `-v`:
  - `RUSTDOCFLAGS="-D warnings" cargo test -p odc-protocol --doc` ran `rustdoc --test` with `-D warnings`, every crate "Fresh";
  - `cargo check -v -p odc-metrics` ran `rustc` with the workspace's `[lints]`, as `--warn=rust_2018_idioms --forbid=unsafe_code '--warn=clippy::…'`, and the doctests' `rustdoc --test` had them too;
  - in the scratch crate, `RUSTDOCFLAGS="-D warnings"` failed a broken link, and an empty `CARGO_ENCODED_RUSTDOCFLAGS` beside it let the build pass with the warning;
  - the same crate given `[lints.rustdoc] broken_intra_doc_links = "deny"` turned "Dirty … the profile configuration changed" for `cargo check -v`, and rustc compiled it again.
- **(Sub-phase 9) The slow start.** A plant answered the fake service's `Watch()` 1.5 s late (`sleep(1500 ms).await` at its top), and each of the three tests ran on its own with it.
  - The old counting failed all three: "4 tries" (floor 5), "1 starts" (floor 3) and "0 tries" (floor 3).
  - The new counting passed all three.

  The plant was undone from the saved file, and its SHA-256 compared.

## 7. Proposed improvements and their justification

| Improvement | Why | Status |
|---|---|---|
| Every line of a panic at critical priority | journald reads a prefix per line; the report's warnings section | Done, `5ab1ecd` |
| A journal line for a failed `READY=1`; `sd_notify_to` | systemd.service(5)'s start timeout; ARC-11; testable without `unsafe` | Done, `a4204aa` |
| A `u128` deadline | SEC-05's pattern; no arbitrary end | Done, `4589c88` |
| clippy with `--all-features` | 4,174 lines unlinted | Done, `ed87eec` |
| Chosen workspace lints, the helper's copy and its test | the Rust Reference's lint reasons; Clippy's lint list; the Rust Book's `Rc::clone` | Done, `c914acd` |
| rustdoc without warnings | rustdoc's lints | Done, `f8d284c` |
| `[workspace.dependencies]` | the Cargo Book's workspace inheritance | Done, `303a09c` |
| zbus without unused defaults | the brief; fewer crates, a smaller lock | Done, `69f7463` |
| Lookups the types prove | an `expect` is an abort | Done, `d2951ad` |
| `O_NOFOLLOW` reads of the state files | SEC-09 | Judged, left (RST-10) |
| A panic hook in each helper | as RST-01 | For Sub-phase 6, with ARC-13 (RST-11) |
| `cargo doc -D warnings` in CI | RST-05's warnings built up unseen | Question for the owner (RST-19); done (Sub-phase 9, 2026-12-04) in CI and in the guard, private items included, `aee95b5` |
| Counting tests that count from the first try (Sub-phase 9, 2026-12-04) | The owner's rule for test margins; the PKGBUILD's `check()` runs them | Done, `c93b5df` (RST-18) |

## 8. Changes actually implemented

1. **Plan D6** (`48c8e38`): `Cargo.toml`'s comment names the alpha as Phase 13.
2. **The panic hook** (`5ab1ecd`): `crates/odc-service/src/runtime.rs`, `tests/panic.rs`.
3. **`READY=1`** (`a4204aa`): `runtime.rs` (`notify_socket`, `sd_notify_to`, `notify_ready`), `main.rs`, the new `tests/notify.rs`.
4. **rustdoc** (`f8d284c`): ten files' comments, in `odc-app`, `odc-e2e`, `odc-manifest`, `odc-metrics`, `odc-render`, `odc-service` and the oracle.
5. **Lookups** (`d2951ad`): `odc-render/src/lib.rs`, `odc-device/src/lp360.rs`, `odc-app/src/ui/display_page.rs`.
6. **Workspace dependencies** (`303a09c`): `Cargo.toml` and eight members' manifests.
7. **zbus's features** (`69f7463`): `Cargo.toml`, `Cargo.lock`, `deny.toml`'s comment, three manifests.
8. **Lints** (`c914acd`): `Cargo.toml`, `crates/odc-gpu-rank/Cargo.toml` and the new `tests/lints.rs`, the bindings' `mod` line, `ffi.rs`, `runtime.rs`, seven `#[must_use]` (protocol, render, ipc, service, app, testkit), four `Weak::clone` (app), the two shared test modules' reasons.
9. **Lint coverage** (`ed87eec`): `tools/guard/src/main.rs`, `.github/workflows/ci.yml`, AGENTS.md (Commands), the README (Development).
10. **The tick's deadline** (`4589c88`): `runtime.rs` (`due_at`), `tests/runtime.rs`.

**What changed in behaviour:** a panic's message line reaches the journal at critical priority; a failed `READY=1` writes an error line, and a non-UTF-8 notification socket is reached; the service no longer ends at its 2³²nd tick; the guard and CI lint more. The shipped programs no longer link zbus's tracing. No frame, D-Bus name, method, error or state key, settings key, polkit action, installed path or pixel changed.

**(Sub-phase 9, 2026-12-04)**, the owner's answer to Q8 (plan D14) and RST-18's correction:

11. **The documentation with warnings as errors, in the guard and in CI** (`aee95b5`, RST-19):
    - `tools/guard/src/main.rs`: `Check`, `CHECKS` and `Check::shown`, with the documentation check between clippy and the tests;
    - `tools/guard/tests/hooks.rs`: the new test, and the `stand_ins` and `path_with` helpers, which the removal test now shares;
    - `.github/workflows/ci.yml`: a step in the test job;
    - AGENTS.md (Commands), the README (Development) and the PRD (How Agents Work on This Project, Enforcement).
12. **The sound helper's counting tests** (`c93b5df`, RST-18): `crates/odc-audio/tests/helper.rs`, with the fake service's `tries`, `first_try` and `tries_within`, `FIRST_TRY` and `sleep_until`, and the three tests.

What changed in behaviour: the guard refuses a commit whose documentation has a rustdoc warning, and CI's test job fails on one. No program of the product changed: no frame, D-Bus name, method, error or state key, settings key, polkit action, installed path or pixel.

**(sign-off, 2026-12-16)**, the test that CI's run at the sign-off failed:

13. **The CPU load's stop test replaces its fake reading** (`eee4082`):
    - `crates/odc-testkit/src/fake_tree.rs`: the new `FakeTree::replace`, and a line in `FakeTree::file`'s comment that points to it;
    - `crates/odc-testkit/tests/fixtures.rs`: the test of `replace`, and `replace` among the paths refused outside the tree;
    - `crates/odc-e2e/src/sensors/tests.rs`: a new test of the cause, and the load test changing its reading with `replace`.

**The failure.** CI's run 49850100396, its first since 2026-11-25, at the sign-off push of `63713c7`, failed `the_cpu_load_stops_itself_at_the_temperature_limit_and_only_there`. The load stopped at 50 °C, but 4.414 s after the test wrote the limit, not within the test's 1 s. The test came in Phase 11 (`8abc392`) and had passed in every run on this PC and in CI before.

**The cause**, the orchestrator's reading, confirmed in the code:
- The test changed the fake reading with `fs::write`, which is `File::create` and then `write_all`. `File::create` opens with `O_TRUNC`, so the file is empty between the two calls.
- The load's watcher looks every 100 ms (`LOAD_WATCH`), through its own registry on the real clock. A look that finds the file empty reads no number. The registry then searches again at once (`Slot::read`), and that search reads the file too (`HwmonCandidate::find` checks its source's value), so the metric is left without a source.
- A metric without a source is looked for again at the next scan, 5 s after the registry's start (`docs/spec/sensors.md`, Sources that appear late). The limit was written about 0.6 s after the start, and the load stopped at the first look after the scan: 0.6 + 4.4 = 5 s. CI's log agrees: the suite took 5.18 s and this test ended last, so at most 0.77 s passed before the write.
- A look comes close to each write by construction: the watcher sleeps 100 ms after each look, and the test writes after sleeping 600 ms. On this PC the look came just after the write, and the load stopped 20 ms after it. On a busy runner, a writer paused between its two calls leaves that look an empty file.

**Not the cause:**
- No Phase 12 commit changed the test, `CpuLoad`, the registry, the hwmon and sysfs readers or `FakeTree::file`. Of the ones near them, `6c72ab2` changed the CPU power source, `bc8672e` added `FakeTree::usb_hid`, and CI's (`2c6efff`, `7fb2538`) changed only how it runs cargo and mise.
- A watcher held up by the busy runner would have stopped at any time, not at the scan.
- A reading seen half written ("5") is a valid temperature under the limit, and the next look would have read the whole one.
- Real sysfs can't show an empty value. It calls the attribute's `show()` once for each read from the start of the file, to fill the whole buffer (the kernel's sysfs documentation). So the registry's rule stays as the spec says, and only the test's way of writing was at fault.

**The fix:**
- `FakeTree::replace` writes the new contents to a hidden file beside the target, numbered so that two writers never share one, and gives it the old file's permission bits. It then renames the new file over the target. rename(2) replaces the name atomically, "so that there is no point at which another process attempting to access newpath will find it missing", so a reader opens either the old file, never changed, or the new one, whole.
- The project's other files that a program reads meanwhile already work this way: the fake service's and fake systemd's state files, the GPU helper's rank file and the settings store.
- `FakeTree::file` is unchanged, and its comment now points to `replace` for a file read meanwhile.

**The test's 1 s ceiling stays.** The owner's rule of ceilings about sixty times the measured figure (2026-11-17) is for work that a slower PC does more slowly, such as the sensor thread's. Here the 100 ms look sets the time, not the PC's speed:
- one second is already ten looks, and the measured stop is one look or less (20 ms here);
- sixty times one look, 6 s, would have passed CI's 4.4 s, which is the lost source the test must catch;
- the test would no longer mean "within a look or two".

**The same pattern elsewhere**, a fake sysfs or proc file written again while another thread or program reads it on the real clock: none but this test. What I looked at, and why each is safe:
- `odc-e2e`'s fake-PC checks in `src/sensors.rs` (the CPU's temperature, usage and power, and the GPUs): one thread, on a fake clock, each write before the read;
- `odc-sensors`' tests (`cpu_temperature`, `cpu_power`, `gpu_metrics`, `gpu_choice`, `procfs`, `registry`): one thread, on a fake or scripted clock;
- `odc-testkit`'s tests (`fixtures`, `hardware_probe`, `sysfs_usb`), `odc-device`'s (`hidraw_fake_tree`, `reconnect`, `recording`) and `odc-dev`'s install tests: one thread, or an in-memory connector;
- `odc-gpu-rank`'s tests (`binary`, `drivers`, `rank`), `odc-service`'s `start` and packaging scriptlet tests, and `odc-e2e`'s `flags_and_fakes`: the tree is written before the program or code that reads it runs;
- the service's runtime, engine and D-Bus tests: their sensors are fakes in memory, and the service itself always reads the system's own roots;
- `odc-e2e`'s cooler reconnect (`src/device.rs`) and its scenario plays (`src/plays.rs`): they write the real kernel's USB `authorized` switch, and only when the cooler's reconnect probes real; the fake reconnect is in memory;
- the real `--only sensors` check: `CpuLoad` reads the real `/sys`;
- the tests of `odc-e2e`'s `app` and `music` modules: one thread.

Two files of another kind, which a fake program writes while a test reads them, are in section 10.

What changed in behaviour: nothing in any program of the product, only a test file and the test kit. No frame, D-Bus name, method, error or state key, settings key, polkit action, installed path or pixel changed.

## 9. Tests and validation results

All on this PC, one at a time. The guard ran fmt, clippy, the whole test suite and the udev rules check at each of the ten commits; from `ed87eec` on, its clippy has `--all-features`.

| Check | Result |
|---|---|
| `cargo test --workspace`, final tree (`4589c88`, through the guard) | Passed: 765 passed, 0 failed, 6 ignored, 118 suites (760 and 116 after Sub-phase 3: three notify tests, the lints test, the tick test; the panic test is its own harness and counts apart) |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` | Passed, no warning, with the new lints |
| `cargo fmt --all --check` | Passed |
| `cargo doc --workspace --no-deps`, with and without `--document-private-items` | No warning (14 before) |
| `cargo deny check` | Passed after each dependency change: advisories, bans, licenses and sources ok, no warning |
| `cargo run --locked -p odc-guard -- history` | Passed: 425 commits checked, 0 binary files in the tree |
| `cargo run -p odc-bindings -- --check` | Passed: the bindings are what the installed headers give |
| `udevadm verify --resolve-names=never packaging/udev/70-opendeepcool.rules tools/dev/reconnect.rules` | Passed, 2 of 2 |
| Layer 2, protocol (`differential_captures`) | Passed, 1 of 1 |
| Layer 2, drawing (the four render differential tests) | Passed, 5 of 5 |
| `cargo run -p odc-e2e -- --only gpu-rank` with this PC's GPU capability (`docs/local/`) | Passed, 6 of 6: the GPU real, the other drivers through fakes |
| `cargo test -p odc-app --features weston-tests` | Passed: 181 passed, 1 ignored, 21 suites, as at the baseline |
| `cargo run -p odc-e2e -- --only app --require weston` | 30 of 31, weston real; `app_real` failed as at the baseline (the packaged service runs without `--dev`; deferred). Tile cost 6.50 % steady, 12.80 % busy, 0.00 % still (ceilings 100, 100, 1 %) |
| `cargo run -p odc-e2e -- --only package --require container`, on `4589c88` with a clean tree | Passed, 26 of 26, container real, about 10 minutes: built the AUR way and the GitHub way with `check()`, from the lock file without `tokio`, `mio` and `wasi`; the AUR builds alike byte for byte; all 18 paths of FILES.md with their modes; installed, upgraded and uninstalled both ways, the root as before; the signed-tag checks; the host's power counters as they were |
| The new tests against their faults | Each failed as it should (section 6) |

**Not run, and why:** `--only sensors` (no change to `odc-sensors` but a comment in `odc-metrics`).

**Deferred to Sub-phase 10** (plan D1; each needs the owner's password while the package is installed):

- `--only service`: the packaged service's start under systemd (`READY=1`, the start check), and its threads with the new deadline (RST-02, RST-09; `odc-service`, `odc-ipc`);
- `--only device`: the cooler's adapter after `Option::insert` (RST-08);
- `--only display`: the drawing after `Metric::index` (RST-08);
- `--only music`: the sound helper and the service's sound path built with zbus's new features (RST-07);
- `app_real`, `--only baseline` and the full run, as for every specialist: every program is built with the new zbus features.

**(Sub-phase 9, 2026-12-04)** All on this PC, one at a time. The starting count was 794 passed, 0 failed, 6 ignored, 119 suites (the tracking file, after `d89b1d9`).

| Check | Result |
|---|---|
| `cargo test -p odc-guard`, before `aee95b5` | Passed: 19 tests, 8 unit tests and 11 in the hooks program, the new one among them |
| The guard's new test against its four plants | Each failed, then passed with the plant undone (section 6) |
| `cargo test --workspace`, before `aee95b5` | Passed: 795 passed, 0 failed, 6 ignored, 119 suites |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo fmt --all --check` | Passed before each commit |
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`, with and without `--document-private-items` | Passed |
| `cargo run --locked -p odc-guard -- history` | Passed: 510 commits checked before `aee95b5`, and 512 at `c93b5df`; 0 binary files in the tree |
| The guard, committing `aee95b5` | It printed "odc-guard: Rust checks: fmt, clippy, doc, test, udev rules" and built the documentation ("Generated … and 25 other files"). Tests: 795 passed, 0 failed, 6 ignored, 119 suites. The udev rules: 2 of 2 |
| The guard, committing `c93b5df` | The same, with "Documenting odc-audio" shown: 795 passed, 0 failed, 6 ignored, 119 suites; the udev rules 2 of 2 |
| The three counting tests, with `Watch()` answered 1.5 s late | The old counting: 3 failed. The new: 3 passed (section 6) |
| `cargo test -p odc-audio --test helper`, five times in a row, after the change | 11 of 11 each, 12.2 to 12.8 s a run |
| `cargo test --workspace`, before `c93b5df` | Passed: 795 passed, 0 failed, 6 ignored, 119 suites |
| `cargo run -p odc-e2e -- --only package --require container`, on `c93b5df` with a clean tree | Passed, 27 of 27, container real, about 11 minutes (details below the table) |
| `coredumpctl list` | 73 entries at the start and after every run: no test left a core dump |
| `/tmp` | The same 29 entries at the start and at the end. Two of my runs had left files there, which I removed (below) |

The package test built the package the AUR way twice with `check()` (195.5 s and 194.0 s, alike byte for byte) and the GitHub way once (191.3 s). It installed, upgraded and uninstalled it both ways, checked the signed tags, and found the root as before. No `packaging/` file changed; it ran because both changed test programs run in `check()`, the guard's new test with a cargo of its own.

**The waits in `helper.rs`, measured** with a temporary instrumented copy: each `within` timed and polling every 1 ms instead of 10, and the fake service's calls timed. Three runs gave the same figures. The owner's rule asks for about sixty times the measured figure:

| The wait: test, what it waits for | Limit | Measured |
|---|---|---|
| `samples`: the first samples | 3 s | 3.2 to 4.3 ms |
| `samples`: attached again after the service closed the pipe | 2 s | 2.2 ms |
| `samples`: the first recorder gone; samples on the new pipe | 1 s; 2 s | at once; up to 1.1 ms |
| `samples` and `wanted`: the recorder stopped after the display left Music | 1 s | 1.1 ms. The bound is the Phase 9 plan's own ("turning it false stops it within one second"), not a margin |
| `wanted`: started on the change | 1 s | 2.1 ms |
| `seat`: the first `Watch()` | 1 s | 2.1 ms (the call itself 1.2 ms after the start) |
| `seat`: recording after the new active session | 1 s | 3.2 ms |
| `wake`: the first recorder | 1 s | 3.2 ms |
| `wake`: the first recorder ended; by design it runs 2.3 s | 4 s | 2309 ms, so 9 ms beyond its 2.3 s |
| `wake`: started again; samples on the new pipe | 2 s; 2 s | 1.1 ms; up to 1.1 ms |
| `wake`: it ran at least 2 s | at least 2 s | 2309 ms. The 300 ms of room hold the test's 10 ms poll and the time until it sees the start, 1.4 to 1.6 ms after the first try |
| `missing`: the pipe closed | 1 s | at once |
| `service`: the first recorder; stopped when it left; its journal line | 2 s; 1 s; 1 s | 3.2 ms; 1.1 ms; at once |
| `service`: attached to the new service; its samples | 2 s; 2 s | 2.1 to 2.2 ms; up to 1.1 ms |
| `forged`: the first `Watch()` | 1 s | 1.1 to 2.1 ms (the call itself 0.7 to 1.1 ms after the start) |
| `program-watch`: each of its four changes | 1 s | 0.03 to 0.06 ms |
| `program-replaced`: the recorder runs; the helper ends; the recorder stopped | 3 s; 2 s; 1 s | 3.2 ms; 0.32 to 0.34 ms; at once |

The waits that show nothing happens (600, 500, 300, 500, 300 and 300 ms) can only pass on a slower PC, which does less in them, so they stay too.

**What my runs left, and what I removed:**
- My first instrumented copy locked one mutex twice in one statement (an `eprintln!` with two `lock()` guards alive at once), so its run hung in the `wake` case. It hung from 14:35 until 17:42, when the session resumed after the account's usage limit.
  - I ended its test program with SIGTERM, so no core dump; its cargo and its private `dbus-daemon` (`setpriv --pdeathsig`) ended with it.
  - I removed its socket folder, `odc-bus-<its PID>-4`, from `/tmp`.
  - Nothing of it was committed.
- The package test left 538 files in `/tmp`: pacman's downloads, 269 packages with their signatures, 482 MB. All were born between 18:03:00 and 18:03:14, during its `pacstrap`, and owned by my account. This is the tracking file's outstanding issue 7, which the Arch Linux follow-up fixes. I removed exactly those files, by name.

**Not run, and why:**
- layer 2: no change to `odc-protocol`'s encoding or to what `odc-render` draws;
- `--only gpu-rank` and `--only sensors`: no change to those crates;
- `odc-bindings --check`: no change to its inputs;
- `cargo deny check`: no change to the dependencies;
- the app's weston tests and `--only app`: no change to the app or its driver.

**Deferred:** CI's run of the new step, to the sign-off push, as RST-03's (the tracking file's outstanding issue 4). Nothing needs Sub-phase 10's password: no program of the product changed, only the guard, CI, the documents and a test file.

**(sign-off, 2026-12-16)** All on this PC, one at a time, with the CPU's temperature read before and after each heavier step. The starting count was 867 passed, 0 failed, 6 ignored, 119 suites (the guard's run on `7fb2538`).

| Check | Result |
|---|---|
| The new test of the cause, `a_reading_seen_empty_costs_the_watcher_its_source_until_the_next_scan` | Passed. On a fake clock, one look at the emptied reading leaves the metric without a source. The limit, written whole before the next look, is read at no look before the scan, and at the scan, 5 s after the start |
| The test of `replace`, `a_replaced_file_is_never_seen_empty_or_half_written`, with `FakeTree::file` planted in its place | Failed as it should: the reader that had opened the file before the change read "50000\n" instead of "49000\n". Passed with the plant undone and the file as before (its hash compared) |
| The cause on the real clock: a temporary test, not committed, running the watcher's loop as `CpuLoad` does but without its busy thread, with the writer paused 300 ms in the middle of its change | Written in place, paused between emptying the file and writing it: the limit was read 4.11 s after the write, at the scan (0.6 + 0.3 + 4.1 = 5 s). Replaced, paused before the rename: read 20 ms after the rename |
| `cargo test -p odc-e2e --lib` | Passed: 24 passed, 0 failed (23 before) |
| `cargo test -p odc-testkit` | Passed: 99 passed, 0 failed, 12 suites |
| The load test alone, run after run, the CPU's temperature read before each run as the sensors check reads it | 2 runs, both passed; the load stopped 20 ms after the limit each time (a temporary print, not committed). The series ended before the third run, at the 50 °C stop set for these runs: the reading was 54 °C, taken as the second run ended. It was 33 °C a few seconds later, and 34 to 40 °C over the next 6 s |
| `cargo clippy -p odc-testkit -p odc-e2e --all-targets --all-features -- -D warnings`, and `cargo fmt --all --check` | Passed |
| `RUSTDOCFLAGS="-D warnings" cargo doc -p odc-testkit --no-deps`, with and without `--document-private-items`, then `cargo doc --workspace --no-deps` without them | Passed, no warning |
| `cargo test --workspace`, before `eee4082` | Passed: 869 passed, 0 failed, 6 ignored, 119 suites (the two new tests) |
| The guard, committing `eee4082` | "odc-guard: Rust checks: fmt, clippy, doc, test, udev rules". Tests: 869 passed, 0 failed, 6 ignored, 119 suites. The udev rules: 2 of 2 |
| `cargo run --locked -p odc-guard -- history`, at `eee4082` | Passed: 556 commits checked, 0 binary files in the tree |

**Why the load test ran alone only twice:** the old test also passed in every run on this PC, so repeating the fixed one here can't tell the two apart; the reproduction with the writer paused does. The fixed test passed five times in all: twice alone, and in the crate's, the workspace's and the guard's runs. After each heavier step (clippy, the workspace's documentation, the guard's run) the reading was 52 to 55 °C, and 41 °C or less again within seconds. The PC was in use meanwhile, and with no test of mine running it read bursts up to 51 °C, the kind of burst the tracking file's Q16 records on this PC with no test running.

**Not run, and why:**
- `--only sensors`: `sensors.rs` changed only in its tests;
- layer 2, `--only gpu-rank`, `odc-bindings --check`, `cargo deny check`, the app's weston tests, `--only app` and the package test: no change to what they check.

**Deferred:** CI's run on the orchestrator's push, which is the proof: CI's runner is where the fault showed. Nothing needs Sub-phase 10's password: no program of the product changed.

## 10. Remaining concerns and recommendations

- RST-10 (SEC-09): revisit if another account ever gets write access to the state folder.
- RST-11: a panic hook in each helper, with ARC-13's journal writers, for Sub-phase 6.
- RST-13: a cast on a reading's path should be a `try_from`; the cast lints stay off.
- RST-16: sort the dev call's names, if a test ever passes two bad ones.
- For the code reviewer (Sub-phase 8): the lints' test reads both manifests' `[lints]` tables and fails on any difference but `unsafe_code`, on purpose; the exemption on `mod bindings` covers only the comment and reason lints.

### Questions for the owner

1. **RST-19:** should CI, and perhaps the guard, build the documentation with warnings as errors (`cargo doc --workspace --no-deps`, `RUSTDOCFLAGS="-D warnings"`)? It is a new check, a few seconds on a warm build. **Recommendation:** yes in CI, at the sign-off with Q7's changes; the guard can stay as it is.

RST-02 adds to Q2's evidence: the failed `READY=1` is now logged, and whether the service also exits waits for the owner's answer.

### The question now answered (Sub-phase 9, 2026-12-04)

1. **Q8 (RST-19):** yes, in CI and in the commit guard (plan D14, "all as recommended", where the orchestrator's recommendation of both stands). Built in `aee95b5`, with private items included, which costs the same time and finds more.

### What remains (Sub-phase 9, 2026-12-04)

- **CI's new step** runs first at the sign-off push, with the other CI-only checks (the tracking file's outstanding issue 4).
- **The package test still leaves pacman's downloads in `/tmp`** (outstanding issue 7), for the Arch Linux follow-up. I removed this run's 538 files.
- **A developer's plain `cargo doc` and the guard's** don't share their output: the guard's flags change what Cargo fingerprints, so after one, the other documents everything again (13.6 to 13.8 s here). This is by design: a process-wide setting would reach `cargo test`'s doctests.
- **Unverified:**
  - whether a toolchain without rustfmt or clippy, such as rustup's minimal profile, passes the new guard test. It is written to: it asserts only on the documentation check, and the guard names every check that fails. It passed here and in the package test's root, but I didn't check whether that root's toolchain had both tools;
  - whether the private-items build finds every fault the public build finds in every case. It did in all five planted cases, and the rustdoc book's `private_intra_doc_links` warns in both modes.

### What remains (sign-off, 2026-12-16)

- **CI's run on the next push** is the proof of `eee4082`: CI's runner is where the fault showed, and this PC never showed it.
- **Two files of another kind**, which a fake program writes while a test reads them. Neither has failed so far, and neither is a sysfs or proc file, so I left them for a later change:
  - `crates/odc-audio/tests/helper.rs`: the fake `pw-record` logs its start with `writeln!` on an unbuffered file, which writes the line in pieces (the toolchain's `default_write_fmt` calls `write_all` for each piece of the format). The test's `runs()`, which `within` polls, could read a line cut short and panic at "a PID and arguments". Writing the whole line with one `write_all` would close it.
  - `crates/odc-e2e/tests/music_tools.rs`: the fake `opendeepcool-audio` writes its PID with `fs::write`, and the harness test waits only until the file exists. Killed between the two calls, the fake would leave the file empty, and "the dev helper was stopped" would then check `/proc/` itself and fail. Waiting for a PID in the file, or writing it beside and renaming it, would close it.
- **Unverified:** whether the 54 °C reading after the load test's second run came from the test's one busy thread or from the PC's own bursts (section 9).

### Scope overlap

- `tools/guard/`, CI's YAML, AGENTS.md's Commands and the README's Development section (RST-03): the lint command, which is this review's; no other rule changed.
- `deny.toml` (RST-07): one comment, kept true after the dependency change.
- The settings app (RST-05, RST-08, RST-04): comments, a `Mode` kept instead of a number, `#[must_use]` and `Weak::clone`; nothing of its look or behaviour.
- `odc-metrics` and `odc-sensors`: none but RST-05's comment.
- **(Sub-phase 9, 2026-12-04)** `tools/guard/`, CI's YAML, AGENTS.md's Commands, the README's Development section and the PRD's Enforcement passage: the documentation check, the owner's answer to Q8, which this review asked. `crates/odc-audio/tests/helper.rs`: RST-18's correction, a test file only; the sound helper itself is unchanged.
- **(sign-off, 2026-12-16)** `odc-testkit`: the new `FakeTree::replace` and its test, which the fix needs. It is test support only, and one test uses it so far.

## 11. Git commit information

| Commit | Subject |
|---|---|
| `48c8e38` | docs: Phase 12 Rust, the workspace manifest names the alpha as Phase 13 |
| `5ab1ecd` | fix: Phase 12 Rust, every line of a panic reaches the journal at critical priority |
| `a4204aa` | fix: Phase 12 Rust, a READY=1 that systemd doesn't get leaves a journal line |
| `f8d284c` | docs: Phase 12 Rust, the documentation comments build without a rustdoc warning |
| `d2951ad` | refactor: Phase 12 Rust, three lookups that only a bug could fail can't fail at all |
| `303a09c` | build: Phase 12 Rust, the workspace names each crate its members share once |
| `69f7463` | build: Phase 12 Rust, zbus is built without the default features nothing uses |
| `c914acd` | build: Phase 12 Rust, the workspace lints say why code is unsafe or allowed, and more |
| `ed87eec` | ci: Phase 12 Rust, clippy also lints the settings app's display tests |
| `4589c88` | fix: Phase 12 Rust, the engine's tick count no longer stops the service after 2^32 ticks |
| This report's own commit (a commit can't name its own hash; the tracking file lists it) | docs: Phase 12 Rust review, the report of Sub-phase 4 |
| `aee95b5` (Sub-phase 9, 2026-12-04) | ci: Phase 12 Rust, the commit guard and CI build the documentation with warnings as errors |
| `c93b5df` (Sub-phase 9) | test: Phase 12 Rust, the sound helper's counting tests count from its first try, so a slow start can't fail them |
| This addition's own commit (Sub-phase 9) | docs: Phase 12 Rust review, the Sub-phase 9 follow-up for Q8 and RST-18 |
| `eee4082` (sign-off, 2026-12-16) | test: Phase 12 Rust, the CPU load's stop test replaces its fake reading, so its watcher never reads it empty |
| This addition's own commit (sign-off, 2026-12-16) | docs: Phase 12 Rust review, the sign-off's fix of the CPU load test's fake reading |

One note on `69f7463`'s message: it says the package's `cargo fetch` downloaded `tokio`, `mio` and `wasi`; `wasi` is a dependency for another target only, so for this platform it was `tokio` and `mio` (RST-07).

## 12. Official documentation and technical references

All read on 2026-11-25.

- The Rust Reference, Diagnostic attributes: lint check attributes, `#[expect]` ("If the expectation is unfulfilled … the `unfulfilled_lint_expectations` lint will be emitted"), lint reasons ("to give context why a certain attribute was added"), <https://doc.rust-lang.org/reference/attributes/diagnostics.html>.
- The Rust Programming Language, chapter 15.4, `Rc<T>`: "Rust's convention is to use `Rc::clone` … we can visually distinguish between the deep-copy kinds of clones and the kinds of clones that increase the reference count", <https://doc.rust-lang.org/book/ch15-04-rc.html>.
- The Rust API Guidelines, checklist: C-CONV-TRAITS, C-GOOD-ERR, C-FAILURE, C-NEWTYPE, C-DEBUG, C-DTOR-BLOCK, C-STRUCT-PRIVATE, <https://rust-lang.github.io/api-guidelines/checklist.html>. Written for published crates; these are `publish = false`, so applied loosely.
- Clippy's lint list (stable), <https://rust-lang.github.io/rust-clippy/stable/index.html>, through Context7 (`/websites/rust-lang_github_io_rust-clippy`): `undocumented_unsafe_blocks`, `allow_attributes_without_reason`, `dbg_macro`, `return_self_not_must_use`, `clone_on_ref_ptr`, `cast_possible_truncation`, and `blanket_clippy_restriction_lints` ("These lints should only be enabled on a lint-by-lint basis and with careful consideration").
- rustdoc's lints: `broken_intra_doc_links`, `private_intra_doc_links`, `invalid_html_tags`, `redundant_explicit_links`, all warn by default, <https://doc.rust-lang.org/rustdoc/lints.html>.
- The Cargo Book: the `[lints]` section, <https://doc.rust-lang.org/cargo/reference/manifest.html#the-lints-section>; Workspaces, the lints and dependencies tables (features "additive with the `features` from `[dependencies]`"), <https://doc.rust-lang.org/cargo/reference/workspaces.html>; `cargo fetch` ("all of the git dependencies and/or registry dependencies are downloaded"), <https://doc.rust-lang.org/cargo/commands/cargo-fetch.html>. Cargo's refusal to combine `lints.workspace = true` with a crate's own lints was not in the pages, so I checked it with cargo 1.99.1.
- The Rustonomicon, FFI, <https://doc.rust-lang.org/nomicon/ffi.html>; the standard library, `std::ptr`, Exposed Provenance, <https://doc.rust-lang.org/std/ptr/index.html>.
- The standard library: `PanicHookInfo`, <https://doc.rust-lang.org/std/panic/struct.PanicHookInfo.html>, and its `Display` in the pinned toolchain's source (`library/std/src/panic.rs`); `Duration::from_nanos_u128`, stable since 1.93, <https://doc.rust-lang.org/std/time/struct.Duration.html#method.from_nanos_u128>.
- sd_notify(3): `$NOTIFY_SOCKET` as a path, an abstract name (`@`) or a `vsock:` address; 0 returned when it isn't set, <https://www.freedesktop.org/software/systemd/man/latest/sd_notify.html>. systemd.service(5), `Type=notify` and `TimeoutStartSec=` ("the service will be considered failed and will be shut down again"), <https://www.freedesktop.org/software/systemd/man/latest/systemd.service.html>. sd-daemon(3), the `<N>` prefixes, as the service's log module cites it.
- open(2), `O_NOFOLLOW` and `O_NONBLOCK`, <https://man7.org/linux/man-pages/man2/open.2.html>; fifo(7), <https://man7.org/linux/man-pages/man7/fifo.7.html>.
- zbus 6.2.0, as Cargo fetched it from crates.io: its `Cargo.toml` (the default features), `src/log.rs` (the no-op logging without `tracing`), `src/fdo/object_manager.rs`.
- **Unverified:** a `vsock:` notification socket, which sd_notify(3) allows and the service doesn't support, as before; systemd sets a path for a system service on the host. Whether a slower CI runner would ever outwait the tests' real-time waits (RST-18).

**(Sub-phase 9, 2026-12-04)** All read on 2026-12-04:

- The Cargo Book, Environment variables, <https://doc.rust-lang.org/cargo/reference/environment-variables.html>:
  - `RUSTDOCFLAGS`, "A space-separated list of custom flags to pass to all `rustdoc` invocations that Cargo performs";
  - `CARGO_ENCODED_RUSTDOCFLAGS`;
  - `CARGO`, "Path to the `cargo` binary performing the build", which the guard's new test uses to find the toolchain.
- The Cargo Book, Configuration, <https://doc.rust-lang.org/cargo/reference/config.html>:
  - `build.rustdocflags`: "There are four mutually exclusive sources of extra flags. They are checked in order, with the first one being used", `CARGO_ENCODED_RUSTDOCFLAGS` first and `build.rustdocflags` last;
  - Command-line overrides, `--config`.
- The Cargo Book, the `[lints]` section, <https://doc.rust-lang.org/cargo/reference/manifest.html#the-lints-section>: a lint's table is "the part before `::` in the lint name", with the levels `forbid`, `deny`, `warn` and `allow`.
- The Cargo Book, `cargo doc`, <https://doc.rust-lang.org/cargo/commands/cargo-doc.html>:
  - `--document-private-items`, "Include non-public items in the documentation. This will be enabled by default if documenting a binary target";
  - `--no-deps` and `--workspace`;
  - `--locked`, "It may be used in environments where deterministic builds are desired, such as in CI pipelines".
- The rustdoc book, Lints, <https://doc.rust-lang.org/rustdoc/lints.html>:
  - which lints warn by default and which are allowed;
  - "except for `missing_docs`, these lints are only available when running `rustdoc`, not `rustc`";
  - `private_intra_doc_links` "has different behavior depending on whether you pass `--document-private-items` or not", and warns either way.
- GitHub Docs, Workflow syntax for GitHub Actions, `jobs.<job_id>.steps[*].env`, <https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax#jobsjob_idstepsenv>: "an environment variable defined in a step will override job and workflow environment variables with the same name, while the step executes".
- What I observed myself, with cargo 1.99.1, is in section 6: where `RUSTDOCFLAGS` and the `[lints]` table go, and the empty `CARGO_ENCODED_RUSTDOCFLAGS`.
- **Unverified:** whether every toolchain that builds the package has rustfmt and clippy. The guard's new test doesn't need them (section 10).

**(sign-off, 2026-12-16)** All read on 2026-12-16:

- rename(2), the Linux man-pages project, <https://man7.org/linux/man-pages/man2/rename.2.html>:
  - "If newpath already exists, it will be atomically replaced, so that there is no point at which another process attempting to access newpath will find it missing";
  - "Open file descriptors for oldpath are also unaffected";
  - `EXDEV` when the two paths are on different filesystems, which the file beside the target never is.
- open(2), <https://man7.org/linux/man-pages/man2/open.2.html>, `O_TRUNC`: "If the file already exists and is a regular file and the access mode allows writing (i.e., is O_RDWR or O_WRONLY) it will be truncated to length 0."
- The standard library, through Context7 (`/websites/doc_rust-lang_stable_std`):
  - `fs::write`, "a convenience function for using File::create and write_all", <https://doc.rust-lang.org/stable/std/fs/fn.write.html>;
  - `File::create`, which "will truncate it if it does" exist, <https://doc.rust-lang.org/stable/std/fs/struct.File.html#method.create>;
  - `fs::rename`, "replacing the original file if to already exists", which "currently corresponds to the rename function on Unix", <https://doc.rust-lang.org/stable/std/fs/fn.rename.html>.
- The pinned toolchain's source, Rust 1.99.1:
  - `library/std/src/fs.rs`: `fs::write` is `File::create(path)?.write_all(contents)`, and `File::create` opens with `.write(true).create(true).truncate(true)`;
  - `library/std/src/sys/fs/unix.rs`: `rename` calls `libc::rename`, and `truncate` becomes `O_TRUNC`;
  - `library/core/src/io/write.rs`: `write_fmt` writes a format with arguments through `default_write_fmt`, which calls `write_all` for each piece (section 10).
- The Linux kernel's documentation, sysfs, "Reading/Writing Attribute Data", <https://docs.kernel.org/filesystems/sysfs.html>: "sysfs will call the method exactly once for each read or write", and "On read(2), the show() method should fill the entire buffer".
- The project's own: `docs/spec/sensors.md`, Sources that appear late; the Phase 11 plan's owner decisions of 2026-11-17 (the load's 50 °C stop, and ceilings wide enough that a slower PC passes).
