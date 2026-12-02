# Phase 12, Sub-phase 8: the independent code review

**Specialist:** Subagent 4, code review, software quality, correctness, reliability and regressions
**Reviewed:** 2026-12-02, on branch `phase-12-deep-review`, from `10e74fe` (Sub-phase 7 closed) to `e1fea62`; CRV-03 fixed in the orchestrator's follow-up, to `b02ba0d`
**Prefix of the findings:** CRV
**Inputs:** the [guideline](../final-deep-review-guideline.md), the [plan](../plans/phase-12-deep-review.plan.md) and its [solution review](../solution-reviews/phase-12-deep-review.review.md), the [tracking file](deep_review_tracking.md), the six reports before this one ([architecture](architecture-review.md), [security](security-review.md), [Rust](rust-review.md), [Arch Linux](arch-linux-review.md), [clean code](clean-code-review.md), [UI/UX](ui-ux-review.md)), every commit from `a27d4fa` to `10e74fe` (90), `AGENTS.md`, `CLAUDE.md`, the PRD (phase table, Phase 12, Decisions Log), the spec, and the code of every crate and tool.

## 1. Executive summary

The code is careful, and the phase's 90 commits did what their messages say. I read every commit of the phase, the product's code in each in full and the tests where a lead named them, and found no behaviour change hidden in a refactor, no test that stopped testing what it tested, and no conflict between the specialists. The one regression the orchestrator had found, the documentation build, is fixed.

I found no Critical or High issue. I found two Medium ones and eight Low ones (CRV-01 to CRV-10):

- **Fixed, each with a check that failed before the fix:**
  - the commit guard checked neither at commit nor at push a tracked file replaced by a symbolic link, so a link whose target held a listed private value reached the remote (CRV-01, Medium);
  - a commit that only removed files ran none of the guard's Rust checks, so removing a source file, an expected frame or the D-Bus contract could break the build unnoticed; this also closes the gap the architecture review left for a removed spec file (CRV-02, Medium);
  - the settings app's client waited for the service's replies inside the loop that takes its signals, so frames that came ahead of a reply could stall it for good, and a change that came while it read the state again could be lost under that state (CRV-03; fixed in the orchestrator's follow-up, with a weston test of the real client against the test kit's fakes);
  - `odc-render`'s public documentation linked to a private item, so `cargo doc` with warnings as errors failed (CRV-06, the tracking file's outstanding issue 5);
  - three tests left a folder in `/tmp` at every run, 189 of them on this PC (CRV-07);
  - stale comments: the tick deadline's fix named as RST-10, and the theme module's description of what it reads (CRV-08).
- **For the designer, through the orchestrator:** the theme reader rejects colour forms Omarchy's own shell accepts and falls back differently for some missing keys (CRV-04, with a question for the owner); Omarchy's picture picker frames a chosen picture 3 px wide, where the app draws 2 px (CRV-05).
- **Notes, not changed:** two edge cases of the commit message check (CRV-09); a dev-interface call that can wait forever after its caller leaves (CRV-10).

I also checked every lead the earlier specialists left (Appendix A) and found evidence for each of the four points the UI/UX review left unverified.

Eight commits of changes, each through the guard, and this report's two. Every password-free check passes. The workspace has 784 tests, against 779 at the start, and `cargo test -p odc-app --features weston-tests` 212, against 209.

## 2. Review scope

- **The phase's commits:** every commit from `a27d4fa` to `10e74fe`, read with `git show`: for correctness and edge cases, behaviour changes inside refactors, tests that stopped testing what they did, stale documents, and conflicts between specialists.
- **The whole project:** logic errors; edge cases (empty and maximum values, negatives, NaN, missing devices, a disconnect during a write, clock jumps, rotation and unit, races between D-Bus calls); error paths that hide a failure; resource leaks; reliability (restarts, the watchdog). I read the service (engine, runtime, D-Bus side, audio, settings, status, watchers, polkit), the device adapter, the sensors' readings and registry, the renderer's value rules, spectrum and movement, the IPC contract's helpers, the sound helper, the boot switch, the GPU helper's writing, the settings app's client and theme reader, the commit guard and the package test's namcap reading.
- **The leads** of Sub-phases 2 to 7, one by one (Appendix A).

Out of scope: the app's look and layout, which belong to the design and its designer (plan D10); what changes an owner decision (section 10).

## 3. Current implementation assessment

- **The service** keeps its threads apart well. The engine never waits for I/O, the device and sensor threads meet it through one-slot mailboxes, and the D-Bus side runs its tasks on one thread whose waits on polkit and the bus are all `await`s, so a slow polkit check holds up only its own call (SEC-14's test proves it); only the settings file's write blocks that thread, by design (RST-15). Every reading is computed in whole numbers, impossible readings give dashes, and the clock is the monotonic one, which a suspend doesn't advance. The settings and ranking files are written atomically. I found no race between D-Bus calls: the D-Bus side's synchronous steps run on one thread, so a GPU change's snapshot request, its choice and its `Apply` reach the sensor thread and the engine in order.
- **The renderer** is pure and tested against the expected frames, the oracle and DeepCreative's captures. `Band::of` (CLN-01) gives every mode and unit the same number and symbol as the code it replaced.
- **The commit guard** is a thorough privacy control, and the security review closed two of its gaps. Its one weak spot was the set of paths it reads from git: it listed what a commit adds or changes, and so missed changes of type (CRV-01) and removals (CRV-02).
- **The settings app's theme reader** parses every value before it reaches the CSS, and handles malformed, missing and out-of-range values with a fallback and a problem line. Compared with Omarchy's own shell, it accepts fewer colour forms (CRV-04).
- **The settings app's client** handles the service's restarts and the session's changes. It waited for replies inside the loop that drains its streams (CRV-03); since `b02ba0d` that loop waits for nothing but its signals.
- **The tests** are strong: the refusal table can't pass by accident, the packaging closure test fails clearly, and the namcap check reads namcap's output where it prints its errors. Their real-time waits are generous for positive checks and short for negative ones, which can only make a negative check pass, never fail (Appendix A, RST-18).

## 4. Identified issues and weaknesses

1. A tracked file replaced by a symbolic link was never checked by the guard (CRV-01).
2. A commit that only removed files ran none of the guard's Rust checks (CRV-02).
3. The settings app's client could stall for good when frames came ahead of a reply, and lose a change that came while it read the state again (CRV-03).
4. The theme reader differs from Omarchy's shell in colour forms and some fallbacks, for themes that use them (CRV-04).
5. The chosen tile's frame is 2 px; Omarchy's picker draws 3 px (CRV-05).
6. The documentation build failed on a public-to-private link (CRV-06).
7. Three tests left their scratch folders behind (CRV-07).
8. Stale comments (CRV-08).
9. Two edge cases of the commit message check (CRV-09).
10. A dev-interface call can keep waiting after its caller left (CRV-10).

## 5. Findings by severity

### Critical

None.

### High

None.

### Medium

#### CRV-01: The commit guard never checked a file replaced by a symbolic link

- **Evidence:** the pre-commit check listed the staged paths with `git diff --cached --name-only --no-renames --diff-filter=ACMR`, and the push check each commit's paths with `git diff-tree … --diff-filter=ACMR` (`tools/guard/src/main.rs` at `10e74fe`). git-diff(1): `T` selects files that "have their type (i.e. regular file, symlink, submodule, …) changed", so `ACMR` leaves them out. In a throwaway repository with the guard's hooks, I committed a file, replaced it with a symbolic link whose target held a made-up listed value, and committed and pushed normally, without `--no-verify`: both hooks accepted, and the bare remote's `cat-file -p main:notes.txt` printed the target.
- **Effect:** a link's target is the blob the repository keeps and publishes. A target holding a listed value, such as a path under the owner's home, which the list names, would be published. A new link (`A`) was checked; only a change of type slipped through. Rule 10.
- **Done:** fixed in `4083141`: both checks take `ACMRT`, so the target is checked like a file's text. A hook test commits and pushes such a link and is refused both times; it failed on the old guard ("accepted").

#### CRV-02: A commit that only removed files ran none of the guard's Rust checks

- **Evidence:** the guard ran fmt, clippy, the tests and the udev check when a staged path matched its list (`runs_rust_checks`), and the staged paths were only those added or changed (`--diff-filter=ACMR`, `main.rs` at `10e74fe`). In a throwaway repository with a `Cargo.toml`, a commit that only removed `crates/x/src/main.rs` printed "no Rust checks: the commit touches no code …" and was accepted. The architecture review's remaining gap (ARC-02) is a narrower case of the same: the parity checklist's test needs every spec file a `replaced:` row links to, so renaming or removing such a file skipped the checks that would fail.
- **Effect:** a commit that removed a source file a `mod` line still names, an expected frame (`docs/spec/frames/`), the contract or the README could break the build or the tests and still pass the guard. AGENTS.md's rule says the guard runs the checks for any commit that *touches* these, and rule 4 says never to commit failing tests; only the next code commit or CI would notice.
- **Done:** fixed in `2e7853c`. A removed path runs the checks when a change of it would, and so does any removed spec file (`removal_runs_rust_checks`), since a checklist row may link to it. An edit of such a spec file still runs nothing, so spec edits stay fast. A hook test removes a document, a source file and a spec file with stand-ins for `cargo` and `udevadm` (coreutils' `true`), so it builds nothing; it failed on the old guard. A unit test pins the rule. AGENTS.md, the PRD's Testing Strategy and the guard's usage say so.

### Low

#### CRV-03: The settings app's client could stall for good behind frames, and lose a change under an older state

- **Evidence** (at `10e74fe`):
  - The client's one loop drains five streams (`StateChanged`, `Frame`, `Levels`, the name's owner, the session) and handles each event in turn. Two handlers awaited the service's calls inside the loop: `owner_changed` and `session_changed` both `connect().await` (`Watch()`, `GetState()`, `WatchFrames()`; `crates/odc-app/src/client.rs:401–408`, `:590`, `:616`). While they waited, no stream was drained.
  - zbus 6.2.0, the locked version: each stream's queue holds 64 messages (`DEFAULT_MAX_QUEUED`, `src/connection/mod.rs:52`), and the socket reader waits for room in it (`sender.broadcast(msg.clone()).await`, `src/connection/socket_reader.rs`). Its documentation: "When the queue is full, no more messages can be received until room is created for more. This is why it's important to ensure that all `MessageStream` instances are continuously polled."
  - When the session turns active again, the service sends `Frame` and, in a Music mode, `Levels` again, ten a second each, while the app's `connect()` waits for three polkit-checked replies.
  - `Reconnect` (each time the window becomes active, `crates/odc-app/src/ui/window.rs:575–581`) ran `connect()` beside the loop, so the loop merged any `StateChanged` that came while that connect read the state, and the connect then put the state it read over it.
- **Effect:** frames that come ahead of a reply fill their stream, the socket reader stops before the reply, and the reply that would let the loop drain the stream is never read: the app shows stale data, and even Start at boot's systemd reads time out on that connection, until it is restarted. A slow polkit check (about 6.4 s, 64 frames) is enough. And a change the service sends after reading the state but that the app takes first is lost until that key changes again.
- **Done:** fixed in `b02ba0d`, with the fake service's two knobs in `0d13a70`. The orchestrator asked for the fix in a follow-up to this review.
  - **The fix:** the loop now waits for nothing but its signals. Every read runs beside it (`spawn_connect`: the first one, a new owner's, the session's and `Reconnect`'s). A `StateChanged` that comes while a read runs is kept, its keys merged in their order into one state's worth (`Waiting`), and merged after the state the read gets. That gives what merging each signal in its order would: a signal the service sent after reading the state is newer than it, and one sent before holds, for every key no later signal changed, what that state holds. A new owner drops what the old one sent.
  - **Why this, not frames and levels apart:** with the loop never waiting, every stream is drained, the state's, the owner's and the session's too, so no queue can fill behind a reply; and the same kept changes close the `Reconnect` race, which drained frames alone would leave. The kept changes are one state's worth however long a read waits, and the look of the app doesn't change: the same views, with a change during a read shown when the read ends.
  - **The tests:** a new weston test (`crates/odc-app/tests/client.rs`) runs the real client against the test kit's fake service and fake logind on private buses. In the first check, after the session turns active again, the fake sends 200 frames ahead of `Watch()`'s answer, and a later mode change must show. In the second, a `Reconnect`'s `GetState()` answers 1.5 s late with the state as it was when the call came, the mode changes meanwhile, and the newer mode must show and stay. Both checks failed on the old client: the first with the whole connection stalled ("not within 10s", and Start at boot's "systemd didn't answer within 1s"), the second with the older mode shown in place of the newer one ("not within 5s"). A unit test pins that the kept changes merge as each signal would, a `CoolerState` the app doesn't know included.
  - **The knobs** (`0d13a70`): `delay_ms` answers `GetState()` late with the state as it was when the call came, and `burst` sends each frame watcher that many frames ahead of `Watch()`'s answer. A burst puts the frames ahead of the reply on the wire whatever the PC's speed, where frames sent on a timer during a delay would depend on it. The fake's own test checks both.

#### CRV-04: The theme reader rejects colour forms Omarchy's own shell accepts (UI, for the designer)

- **Evidence:** Omarchy's shell, as packaged, read on 2026-12-02:
  - `shell/Commons/Color.qml` (`flatColor`) takes a palette role (`foreground`, `text`, `accent`, `urgent`, `muted`, `background`), `transparent`, or a reference to any other `section.key` of `shell.toml` (followed in chains), before a colour; `shell/Commons/BorderGeometry.js` (`canonicalColor`) takes `#RGB`, `#RRGGBB`, `#RRGGBBAA`, `rgb(RRGGBB)`, `rgba(RRGGBBAA)`, decimal `rgb(r,g,b)` and `rgba(r,g,b,a)`, and `0xAARRGGBB`. `shell/Commons/Style.qml` even defaults `normal-color` to the role `foreground`.
  - The app (`crates/odc-app/src/theme.rs`, `parse_colour`, `Section::resolve`) takes only `#RRGGBB`, `#RRGGBBAA`, `rgb(RRGGBB)`, `rgba(RRGGBBAA)` and their gradients, and `hyprland.<key>` outside `[controls]`, as P10-05 lists. Any other form is rejected with a problem line and replaced by the fallback, so a `selected-color = "accent"` that Omarchy draws in the accent, the app draws in the foreground.
  - Keys the shell reads and the app doesn't: `[controls]` `pressed-color` (the app fills a pressed control in `normal-color`), `hover-cursor-border-width` and `focus-border-width` (the app draws hover and focus at the normal width), `[tooltip]` `border-width` (the app draws 1 px).
  - Fallbacks for missing keys that differ from the shell's: a `[popups]` without `border-width` draws in the shell's dropdowns at `[controls]` `normal-border-width` (`Ui/Dropdown.qml:30`, `Commons/Border.qml`, `surfaceWidths`), in the app at 1 px; a missing `[image-picker]` border is the foreground at 0.28 in the shell (`Color.qml`, `imagePicker`), and `[controls]` `normal-border` at its alpha in the app (D67's choice).
  - No stock theme is affected: their `shell.toml` is written from Omarchy's template with hex values, the normal, hover and focus widths at 1 (the chosen state's at 0) and no `[popups]` `border-width`, and the UI/UX review's local check found no problem line in the 23 of them.
- **Effect:** a theme that ships its own `shell.toml` with these forms or keys is shown differently from Omarchy's own surfaces, which plan D12 asks the app not to do.
- **Done:** not changed: the look is the designer's (plan D10), and the accepted forms are P10-05's, the owner's. Question for the owner, Q-CRV-1, and for the designer through the orchestrator.

#### CRV-05: Omarchy's picture picker frames a chosen picture 3 px wide; D67 draws 2 px (UI, for the designer)

- **Evidence:** Omarchy's `shell/plugins/image-picker/ImagePicker.qml:834–835`, as packaged: `strokeColor: item.selected ? root.selectedBorder : root.unselectedBorder` and `strokeWidth: item.selected ? 3 : 1`, a stroke on each slice's edge. D67 frames a chosen tile in 2 px (its border and a 1 px inset ring, `app.css`), and its other tiles at the normal width, 1 px. The UI/UX review left the picker's width unverified (its section 10).
- **Effect:** under an Omarchy theme the chosen tile's frame is one pixel thinner than the picker's, where plan D13 asks for a tile "framed as Omarchy's picture picker frames a chosen picture". The unchosen tiles' 1 px matches.
- **Done:** not changed: the designer's (plan D10). Evidence for the designer.

#### CRV-06: `odc-render`'s public documentation linked to a private item

- **Evidence:** since `47dd9be`, `picture`'s comment linked to `Band::of`, which is `pub(crate)` (`crates/odc-render/src/lib.rs:78`); `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` failed with `rustdoc::private_intra_doc_links`, with and without `--document-private-items` (the tracking file's outstanding issue 5).
- **Done:** fixed in `de55170`: the comment names the public `Band`. Both builds pass, and pass again after every other change of mine. The same slip nearly entered my own comment commit (`e1fea62`): only building the documentation caught it, which is new evidence for Q8 (section 10).

#### CRV-07: Three tests left their scratch folders in `/tmp`

- **Evidence:** `folder("choice")` (`crates/odc-e2e/src/music.rs`), `scratch("snapshot-walk")` and `scratch("snapshot-sha")` (`crates/odc-pkg-test/src/snapshot.rs`) name their folder after the process ID, clear it before they run, and never after. They are unit tests in `src/`, where Cargo doesn't set `CARGO_TARGET_TMPDIR`, so they use the temporary directory. 189 such folders were in `/tmp` on this PC; the three tests alone took the count from 186 to 189. No other test leaves one (every other kind was absent after a full workspace run).
- **Done:** fixed in `f4b0770`: each removes its folder at its end, as the project's other such tests do. The same tests then left none (189 before and after, and after the guard's full run). `remove_dir_all` doesn't follow the walk test's links (std::fs).

#### CRV-08: Stale comments

- **Evidence:** the tick deadline's comment and its test's named the fix RST-10, which the Rust review numbers RST-09 (`crates/odc-service/src/runtime.rs:240`, `tests/runtime.rs:226`); the theme module's comment said it reads only `shell.toml`'s `[controls]` and that every missing key takes the default theme's value, and the selected border's comment that every chosen tile and toggle is drawn in `--accent`, both untrue since D58 and D67 (`crates/odc-app/src/theme.rs`).
- **Done:** fixed in `9a5218d` and `e1fea62`, comments only.

#### CRV-09: Two edge cases of the commit message check (SEC-02)

- **Evidence**, each tried in a throwaway repository with git 2.56:
  - A message given with `-m` that holds a line shaped like git's scissors line (`# ------------------------ >8 ------------------------`) keeps every line (cleanup `whitespace`), but the commit-msg hook stops reading there, so a listed value after it passes the commit. The push check reads recorded messages whole and refused it; the remote got nothing.
  - An editor commit (`git commit -e`) is refused with "the commit message contains a sensitive value" when an untracked file's name, which git's template lists in its comment lines, holds a listed value, though the recorded message won't hold it. The template also names the branch.
- **Effect:** neither publishes anything: the first is caught at push, and the second refuses too much, with a reason that names the message.
- **Done:** no change. Telling git's template lines from the user's own would need git's comment string, its scissors rule and its cleanup mode, which the hook can't know. A note.

#### CRV-10: A dev-interface `ReleaseCooler()` can wait for the rest of the service's run

- **Evidence:** `release_cooler` sends `Release` and waits until the status says released (`crates/odc-service/src/dbus.rs:1099–1108`). If the session's holder leaves the bus before the device thread takes the order, `gone` ends the session and sends `Resume` (`:470–506`); when the device thread then takes both, the status goes from released back to not released between two of the waiting task's looks, and the task keeps looking at each pulse, about once a second, for good.
- **Effect:** one idle task on the dev copy only, after a test is killed in the middle of that call; no reply is waited for, since the caller is gone.
- **Done:** a note: the dev copy only, and invisible from outside, so no regression test can show it. The loop could also end when the session is no longer the caller's.

## 6. Evidence

- **Throwaway repositories** (in my scratch folder, outside the repository, with the built guard as the hooks, a made-up listed value and git's `-c` options, never this repository's configuration):
  - a deletion-only commit of `crates/x/src/main.rs` with a `Cargo.toml` present: "no Rust checks", accepted (CRV-02);
  - a file replaced by a link to a target holding the listed value: accepted at commit and at push, the remote's blob holding the target (CRV-01);
  - a fake scissors line in an `-m` message: accepted at commit, refused at push; an editor commit with an untracked file named with the value: refused (CRV-09).
- **Each fix's check failed before it:**
  - `a_file_replaced_by_a_link_is_checked_at_commit_and_at_push`: "accepted, expected \"notes.txt contains a sensitive value\"" on the old guard;
  - `a_commit_that_only_removes_files_runs_the_rust_checks_when_one_matters`: "crates/x/src/lib.rs: odc-guard: no Rust checks …" on the old guard;
  - the documentation build: the `private_intra_doc_links` error before `de55170`;
  - the scratch folders: 186 → 189 for one run of the three tests before `f4b0770`, 189 → 189 after;
  - the client's weston test (CRV-03), on the old client: `frames_ahead_of_a_reply_never_stall_the_client` failed with "a change after 200 frames ahead of an answer shows: not within 10s", and the app's own line "start at boot: systemd didn't answer within 1s" showed the whole connection stalled; `a_change_that_comes_while_the_state_is_read_is_kept`, run alone, failed with "the change that came while the state was read stays: not within 5s". Both passed on the fixed client, three runs in a row.
- **zbus 6.2.0**, the source Cargo fetched (`src/connection/mod.rs` lines 52 and 164–168, `src/connection/socket_reader.rs`), for CRV-03; and `zbus_macros` 6.2.0's documentation of the interface methods' special arguments (`connection`, `header`, `signal_emitter`) and `SignalEmitter::new` and `set_destination` (`src/object_server/signal_emitter.rs`), which the fake's `burst` uses.
- **GTK 4.24.1's source** for the D69 lead and the tooltip point (Appendix A): `gtk/gtkwidget.c` (`GTK_STATE_FLAGS_DO_SET_PROPAGATE` is `INSENSITIVE | BACKDROP`), `gtk/gtkmain.c` (`gtk_synthesize_crossing_events` sets `PRELIGHT` on every widget from the new target up through its ancestors), `gtk/gtktooltip.c` and `gtk/gtktooltipwindow.c` (the tooltip window, CSS name `tooltip`, is made a child of its native with `gtk_widget_set_parent`).
- **Omarchy's shell, as packaged**, read on the development PC: `Commons/Color.qml`, `Commons/BorderGeometry.js`, `Commons/Style.qml`, `Commons/Border.qml`, `Ui/Dropdown.qml`, `Ui/Button.qml`, `plugins/image-picker/ImagePicker.qml`, and `default/themed/shell.toml.tpl`, for CRV-04, CRV-05 and the unverified points. Only their shell's rules are quoted here; nothing of the PC.
- **namcap 3.6.0's `namcap.py`**, as installed: every error is printed to standard output, an unreadable path as "Error: Problem reading …" followed by the usage.
- **The test helper's made-up themes:** none of their 25 colours appears in a stock Omarchy theme's `colors.toml` or `hyprland.lua` (searched).

## 7. Proposed improvements and their justification

| Improvement | Why | Status |
|---|---|---|
| The guard checks changes of type | rule 10; git-diff(1)'s `T` | Done, `4083141` |
| Removals run the guard's checks, and so does a removed spec file | rule 4; AGENTS.md's "touches"; ARC-02 | Done, `2e7853c` |
| The documentation builds with warnings as errors | rustdoc's `private_intra_doc_links`; RST-05 | Done, `de55170` |
| Tests remove their scratch folders | the project's own convention; 189 left on this PC | Done, `f4b0770` |
| Comments say what is built | they mislead the next change | Done, `9a5218d`, `e1fea62` |
| The app's client takes its signals while it waits, and keeps a change that comes during a read | zbus 6.2's own warning; a change newer than the state read | Done, `b02ba0d` (the fake's knobs `0d13a70`) |
| The theme reader takes Omarchy's other colour forms and widths | plan D12 | Question Q-CRV-1, and the designer (CRV-04) |
| A 3 px picker frame | plan D13; Omarchy's picker | The designer (CRV-05) |
| `cargo doc -D warnings` in CI, or in the guard | two public-to-private links in one phase | Evidence for Q8 |

## 8. Changes actually implemented

1. **The documentation link** (`de55170`): `crates/odc-render/src/lib.rs`, a comment.
2. **The review references** (`9a5218d`): `crates/odc-service/src/runtime.rs`, `crates/odc-service/tests/runtime.rs`, comments.
3. **The scratch folders** (`f4b0770`): `crates/odc-e2e/src/music.rs`, `crates/odc-pkg-test/src/snapshot.rs`.
4. **Changes of type** (`4083141`): `tools/guard/src/main.rs` (`ACMRT` at commit and push), `tools/guard/tests/hooks.rs` (a new test).
5. **Removals** (`2e7853c`): `tools/guard/src/checks.rs` (`removal_runs_rust_checks` and its unit test), `main.rs` (the removed paths, the usage), `tests/hooks.rs` (a new test), `AGENTS.md` (Commands), the PRD (Testing Strategy, When they run).
6. **The theme module's comments** (`e1fea62`): `crates/odc-app/src/theme.rs`, comments.
7. **The fake service's knobs** (`0d13a70`): `crates/odc-testkit/src/fake_service.rs` (`delay_ms` and `burst`, documented with the state file's other keys, and their parse refusals), `crates/odc-testkit/tests/fake_service.rs` (a new test).
8. **The client** (`b02ba0d`): `crates/odc-app/src/client.rs` (`spawn_connect`, `Waiting`, `apply`; the loop's handlers wait for nothing; a unit test), the new weston test `crates/odc-app/tests/client.rs` and its target in `crates/odc-app/Cargo.toml`.

What changed in behaviour: the guard refuses a link whose target holds a listed value, and runs its checks for a commit that removes code, a document the tests read or a spec file. The settings app's client reads the service beside the loop that takes its signals, and shows a change that comes during a read after the state it reads, where it could stall or lose that change; nothing it shows looks different. Nothing else of the product changed: no frame, D-Bus name, method, error or state key, settings key, polkit action, installed path or pixel.

## 9. Tests and validation results

All on this PC, one at a time. The guard ran fmt, clippy with `--all-features` and `-D warnings`, the whole test suite and the udev rules check at each of my eight code commits.

| Check | Result |
|---|---|
| `cargo test --workspace` at the start (`10e74fe`) | 779 passed, 0 failed, 6 ignored, 118 suites (2 min) |
| `cargo test --workspace`, through the guard at each commit | `de55170`, `9a5218d`, `f4b0770`: 779 passed; `4083141`: 780; `2e7853c` and `e1fea62`: 782; `0d13a70`: 783; `b02ba0d`: 784 passed, 0 failed, 6 ignored, 118 suites |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `cargo fmt --all --check` | Passed, through the guard at each commit; the new weston test is linted with every feature |
| `udevadm verify --resolve-names=never packaging/udev/70-opendeepcool.rules tools/dev/reconnect.rules` | 2 of 2, through the guard at each commit |
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`, with and without `--document-private-items` | **Failed at the start** (CRV-06); passed after `de55170`, and again after `b02ba0d`, my last change, both ways |
| `cargo run --locked -p odc-guard -- history` | Passed: 493 commits checked, 0 binary files in the tree (after `b02ba0d`) |
| `cargo deny check` | Passed: advisories, bans, licenses and sources ok, no warning (no dependency changed) |
| Layer 2, drawing (the four render differential tests) | Passed, 5 of 5 (for `de55170`, a comment in `odc-render`) |
| `cargo test -p odc-app --features weston-tests` | After `e1fea62`: 209 passed, 1 ignored, 21 suites. After `b02ba0d`, my last change to `odc-app`: 212 passed, 1 ignored, 22 suites (the client's two checks and its unit test) |
| `cargo test -p odc-app --features weston-tests --test client` | On the old client both checks failed (section 6); on the fixed one 2 passed, three runs in a row (0.5 s and 2.2 s) |
| `cargo run -p odc-e2e -- --only app --require weston` | After `e1fea62` and again after `b02ba0d`: 30 of 31 passed, weston real; `app_real` failed as at the baseline (the packaged service runs without `--dev`; deferred to Sub-phase 10). Tile cost 6.20 % steady, 12.70 % busy, 0.00 % still |
| The new checks against their faults | Each failed before its fix (section 6) |

**Not run, and why:** layer 2 for the protocol, the bindings check, `--only gpu-rank`, `--only sensors` and the package test: none of my changes touches `odc-protocol`, the kernel structures, `odc-gpu-rank`, `odc-sensors` or `packaging/`.

**Deferred to Sub-phase 10** (plan D1): the app's run against the real service (`app_real`), which drives the client's real reconnects. My other changes touch no service, device, sound or drawing behaviour; the real-cooler runs, the baseline and the full run stay deferred as for every specialist.

**One crashed run.** My first run of the new weston test, before its window had the test's announcer (GTK's test accessibility backend has none, decisions log D49), crashed the test program (SIGSEGV in `gtk_accessible_announce`). It left a core dump of the test binary in the PC's core dump store and its two private buses running; I stopped those two `dbus-daemon`s, which were the crashed test's own, and their two empty socket folders stay in `/tmp` until the next restart. The test sets an announcer since, as the other weston tests do.

## 10. Remaining concerns and recommendations

- **CRV-09, CRV-10:** notes; nothing to do unless the owner wants the hook's refusal text to say that git's template lines count.
- **The test kit's private buses outlive a crashed test:** `PrivateBus` starts `dbus-daemon` with nothing that ends it when the test program dies, where the accessibility bus runs through `setpriv --pdeathsig KILL` (`crates/odc-testkit/src/bus.rs`); a test that crashes leaves its buses running (seen once in this review, section 9). A note: only a crash leaves them, and their folders are named after the dead process.
- **The guard's other limits stay as the security review described them:** it can refuse only listed values. The tag object's own `tag <name>` header isn't checked, only the name the tag gets on the remote; pushing a tag under another name than its own is the one way past it, and an unlikely one.
- **For Sub-phase 9:** the security review's Appendix A drafts the entry-points update (Q3). If the owner approves it, its line on the commit guard should add "a link's target" (CRV-01). The guard's checks now also run for removals (CRV-02); that changes when the Rust checks run, not what an entry point refuses.

### Questions for the owner

| # | From | Question | Recommendation |
|---|---|---|---|
| Q-CRV-1 | CRV-04 | Under an Omarchy theme the app shows the theme's colours as it gives them (plan D12), but its reader accepts only the colour forms P10-05 lists. Omarchy's own shell also takes palette roles (`accent`, `foreground` and so on), `transparent`, references to other `shell.toml` keys, `#RGB`, decimal `rgb()`/`rgba()` and `0xAARRGGBB`, and reads a few keys the app doesn't (`pressed-color`, the hover and focus border widths, the tooltip's border width). Should the app take what Omarchy's shell takes, so a theme that writes them looks the same in both? No stock theme writes them | Yes, as the designer specifies, each value still parsed and written back as numbers, so the CSS still holds nothing a theme wrote verbatim; low priority, since no stock theme is affected |

**Evidence for existing questions:**

- **Q8 (RST-19, the documentation in CI):** this phase produced a public-to-private documentation link twice: `47dd9be` committed one, and my own comment commit would have, had I not built the documentation. Neither the guard nor CI runs `cargo doc`. I agree with the Rust review: in CI at the sign-off; the guard could run it too, a few seconds on a warm build.
- **Q9 (ARL-02):** no new evidence.

### UI findings for the designer (plan D10)

- **CRV-04:** the colour forms, keys and fallbacks above, for a theme that ships its own `shell.toml`.
- **CRV-05:** the picker's chosen frame is 3 px in Omarchy's shell, 2 px in D67.
- **The UI/UX review's unverified points**, with the evidence I found (Appendix A): a tooltip's CSS node is a child of the window's in GTK 4.24.1, so the `:root` tokens should reach it; GTK sets the same backdrop flag S-14 sets once the compositor reports the window unfocused; Omarchy's dropdowns draw a `[popups]` without `border-width` at `[controls]` `normal-border-width`, 1 px in every stock theme, as the app does.

### Scope overlap

- `tools/guard/` (CRV-01, CRV-02): the guard is the security review's privacy control and the architecture review's test trigger; both changes close gaps in what it reads from git, within the rules it already had (rule 10; P5-08 and rule 4).
- `AGENTS.md` and the PRD's Testing Strategy (CRV-02): one sentence each, as "When a rule or command changes, update this file in the same commit" asks. No rule's meaning changed.
- `crates/odc-app/src/theme.rs` (CRV-08): comments only; nothing of the app's look or behaviour.
- `crates/odc-app/src/client.rs` and the test kit's fake service (CRV-03): the client's D-Bus side, not its look or layout, which stay the designer's; the reliability fix the orchestrator asked for in its follow-up.
- `crates/odc-e2e`, `crates/odc-pkg-test` (CRV-07): test hygiene only.

## 11. Git commit information

| Commit | Subject |
|---|---|
| `de55170` | docs: Phase 12 code review, odc-render's documentation builds again with warnings as errors |
| `9a5218d` | docs: Phase 12 code review, the tick deadline's comments name the Rust review's RST-09 |
| `f4b0770` | test: Phase 12 code review, three tests remove their scratch folders when they pass |
| `4083141` | fix: Phase 12 code review, the commit guard checks a file replaced by a symbolic link |
| `2e7853c` | fix: Phase 12 code review, a commit that only removes code or a spec file runs the guard's checks |
| `e1fea62` | docs: Phase 12 code review, the theme module's comments say what it reads since D58 and D67 |
| `54d7186` | docs: Phase 12 code review, the report of Sub-phase 8 |
| `0d13a70` | test: Phase 12 code review, the app's fake service can answer late and send frames ahead of an answer |
| `b02ba0d` | fix: Phase 12 code review, the settings app's client never stalls behind frames and keeps a change that comes while it reads the state |
| This update's own commit (a commit can't name its own hash; the tracking file lists it) | docs: Phase 12 code review, the report records CRV-03's fix and its checks |

## 12. Official documentation and technical references

All read on 2026-12-02.

- git-diff(1), `--diff-filter` ("Select only files that are Added (A), Copied (C), Deleted (D), Modified (M), Renamed (R), have their type (i.e. regular file, symlink, submodule, …) changed (T) …"), <https://git-scm.com/docs/git-diff>; git-commit(1), `--cleanup`, <https://git-scm.com/docs/git-commit>; githooks(5), `pre-commit`, `commit-msg`, `pre-push`, <https://git-scm.com/docs/githooks>. Behaviour checked with git 2.56 in throwaway repositories.
- The rustdoc book, lints, `private_intra_doc_links` ("This lint warns by default. This lint detects when intra-doc links from public to private items"), <https://doc.rust-lang.org/rustdoc/lints.html>.
- The Rust standard library, `std::fs::remove_dir_all` ("This function does not follow symbolic links and it will simply remove the symbolic link itself"), <https://doc.rust-lang.org/std/fs/fn.remove_dir_all.html>.
- The Cargo Book, environment variables, `CARGO_TARGET_TMPDIR` ("Only set when building integration test or benchmark code"), <https://doc.rust-lang.org/cargo/reference/environment-variables.html>.
- zbus 6.2.0, the source Cargo fetched from crates.io for the locked version: `src/connection/mod.rs` (`DEFAULT_MAX_QUEUED`, 64; the `Connection` documentation: "When the queue is full, no more messages can be received until room is created for more. This is why it's important to ensure that all `MessageStream` instances are continuously polled"), `src/connection/socket_reader.rs` (each message broadcast to its streams with `.await`).
- GTK 4, CSS overview, the pseudo-classes (`:focus-visible` "Set on focus widget and all ancestors, unlike CSS"; `:hover`, `:active`, `:checked`, `:selected`, `:backdrop`, `:disabled` as their state flags), <https://docs.gtk.org/gtk4/css-overview.html>.
- GTK 4.24.1's source on GNOME's GitHub mirror: `gtk/gtkwidget.c` (`GTK_STATE_FLAGS_DO_SET_PROPAGATE`, `GTK_STATE_FLAGS_DO_UNSET_PROPAGATE`), <https://github.com/GNOME/gtk/blob/4.24.1/gtk/gtkwidget.c>; `gtk/gtkmain.c` (`gtk_synthesize_crossing_events`), <https://github.com/GNOME/gtk/blob/4.24.1/gtk/gtkmain.c>; `gtk/gtktooltip.c` (`gtk_tooltip_set_surface`) and `gtk/gtktooltipwindow.c` (`gtk_tooltip_window_set_relative_to`, the CSS name `tooltip`), <https://github.com/GNOME/gtk/blob/4.24.1/gtk/gtktooltip.c>, <https://github.com/GNOME/gtk/blob/4.24.1/gtk/gtktooltipwindow.c>.
- Omarchy's shell, its package's own files as installed on the development PC (named here by file only): `shell/Commons/Color.qml`, `shell/Commons/BorderGeometry.js`, `shell/Commons/Style.qml`, `shell/Commons/Border.qml`, `shell/Ui/Dropdown.qml`, `shell/Ui/Button.qml`, `shell/plugins/image-picker/ImagePicker.qml`, `default/themed/shell.toml.tpl`.
- namcap 3.6.0, `namcap.py` as installed (errors on standard output).
- `zbus_macros` 6.2.0, the interface macro's documentation (`src/lib.rs`): "`connection` - This marks the method argument to receive a reference to the `Connection` on which the method call was received", with `header` and `signal_emitter`; zbus 6.2.0's `src/object_server/signal_emitter.rs` (`SignalEmitter::new(conn, path)`, `set_destination(mut self, destination: BusName<'s>) -> Self`), both from the crates Cargo fetched for the locked versions.
- **Unverified:** a tooltip's pixels (the evidence says the tokens reach its CSS node; no test hovers); a real loss of window focus under a compositor with a seat; how often polkit takes over six seconds to answer (CRV-03); the client's reconnects against the real service, which `app_real` drives in Sub-phase 10.

## Appendix A: the leads, one by one

| Lead | Verdict and evidence |
|---|---|
| **ARC-02**, the checklist's spec links | Mattered little alone (one `replaced:` row links a spec file today), but it was one case of a wider gap: removals ran no checks. Closed by CRV-02 |
| **ARC-01**, the closure test's panic | Fails clearly: a path dependency outside the members panics naming the crate and the key, and an empty list of programs fails the final equality. It can't pass by accident. A path that doesn't exist panics without the key's name, but Cargo refuses such a manifest before any test runs |
| **SEC-02**, the message checks | Against git-commit(1)'s cleanup modes: `strip`, `whitespace` and `verbatim` keep no more than the hook checked; `scissors`, with an editor, drops only what follows the scissors line, which the hook skips too. `core.commentChar`, `auto` included, is handled: any comment string without whitespace before the scissors text. Tried with `-m` and with an editor in a throwaway repository. Two edge cases remain (CRV-09); neither publishes anything |
| **SEC-06**, the name checks | A deletion publishes no new name and is rightly skipped; a rename is a new path (`--no-renames`), checked; a tag's remote name and message are checked (the tag object's own name header isn't: section 10). Checking names led to CRV-01 |
| **SEC-03, SEC-14**, the refusal tests | The method table must equal `dbus.md`'s list, sorted, so a new method or a missing one fails, and an empty parse fails too. The held-polkit test's waits are positive (up to 3 s, ending early), so a slower PC passes; its "nothing comes" waits (400 ms) can only pass, never fail, on a slower PC |
| **SEC-05** (`6c72ab2`) | Correct: `checked_sub` gives no value for a counter above its range, the reading is dashes for that second, and the counters are already kept, so the next interval starts there |
| **SEC-04** (`a5b4e3f`), `deny.toml` (`ddabef9`) | Consistent with the service's unit; `cargo deny check` passes with the scopes at `all` |
| **RST-01**, the panic hook | Every line of the message gets its prefix, a blank line its prefix alone; a trailing newline adds nothing; a payload that isn't a string gives the place line only. The hook names no thread, as before; the place names the code |
| **RST-02**, `sd_notify_to` | Abstract names and paths that aren't UTF-8 are tested. A `vsock:` address is taken as a path, the send fails, and `READY=1`'s failure is now logged: unsupported but no longer silent (a vsock host unverified) |
| **RST-09**, `due_at` | The same deadline for every tick before 2³²: both give n ÷ 10 seconds and (n mod 10) × 100 ms |
| **RST-04**, the lints test | It compares both `[lints]` tables whole, but `unsafe_code`; the exemption on `mod bindings` names only `allow_attributes_without_reason` and `undocumented_unsafe_blocks` |
| **RST-07**, zbus's features | No `ObjectManager` and no `tracing` anywhere in the workspace's code; the real D-Bus runs come in Sub-phase 10 |
| **RST-10 references, `69f7463`'s message** | The references fixed (CRV-08); the message stays, as commits aren't rewritten, and the Rust review's section 11 corrects it |
| **The scratch folders** | Fixed (CRV-07); no other test leaves one |
| **RST-18**, real-time waits | The positive waits are long enough. The sound helper's counting tests (`helper.rs`) count tries in a fixed window from the helper's start, with floors that hold until a start about a second late, roughly twenty times this PC's; a PC that slow would fail them. Counting from the first try would remove that. Left as a note |
| **RST-16** | No test passes two bad names, so hash order can't make one flaky |
| **ARL-01**, namcap | namcap prints every error to standard output, which the check reads; namcap missing fails the step's exit status; a missing package prints "Error: Problem reading …" and fails; namcap runs only on the one package the build made. An empty output passes, which needs namcap to say nothing of a package with five programs. Kept within `depends` by its unit test |
| **ARL-04**, `checkdepends` | Installing them before the first snapshot keeps the before-and-after comparison meaning what it did: otherwise `makepkg -s` would install them and the uninstall would leave them. The pin test names the reason |
| **ARL-05**, the launcher entry | `desktop-file-validate` must print nothing; `xmllint` must name `svg` as the root; a missing tool fails naming its package. CI's run of it waits for the sign-off |
| **ARL-14**, the dev GPU-rank drop-in | The order doesn't occur in the dev setup's normal use: nothing starts the helper but the service's `Wants=`, `Before=` the service, so the service's 0750 comes last; only a hand start while the dev service runs would leave 0700 |
| **ARL-02** | Not changed (Q9); no new evidence |
| **CLN-01**, `Band::of` | The same number and symbol for every mode, unit and rotation as the per-kind code it replaced (read side by side); the expected frames and layer 2 pass |
| **CLN-02 to CLN-06, CLN-08** | Behaviour-preserving, read diff by diff: the same pictures, ports, shared `Arc`s, poison handling, and every D-Bus call's checks, order and journal lines; namcap's module a pure move |
| **CLN-07**, the helpers' hooks | Every line prefixed; the hooks don't abort, and the release build's `panic = "abort"` ends the program after them; each tested as a child program |
| **CLN-12, CLN-15** | Weighed: no defect in either; the app's prefix and `odc-e2e`'s usage text agree with the code today. Left |
| **D58, D66, D67**, the theme reader | Malformed, missing and out-of-range values each take a fallback with a problem line; NaN, infinities, alphas outside 0–1 and widths over 16 px are refused. No value a theme gives in an accepted form is changed, but a text colour's own alpha (D39, which the designer kept). The forms it doesn't accept: CRV-04 |
| **D66**, `inactive_alpha` and `:backdrop` | Omarchy's 0.96 only for an Omarchy theme in Transparent; the own themes get their active alpha in both states; a missing `selection` takes 0.35 |
| **D67**, the class `omarchy` | `set_theme` recomputes all four classes at every theme change; an own theme always has corners (`default_theme` sets them, `with_window` keeps them), so it never gets the class |
| **D68, D60, D61, D62** | The size groups live on through their widgets (GTK's documentation); announcements once per change, none when they go; `describe(None)` clears a description; the limits apply. `basics.rs` only adds checks; `--only app` 30 of 31 |
| **S-14, S-7, tooltips** | S-14 sets the flag GTK's `ensure_state_flag_backdrop` sets when the compositor reports the window unfocused (GTK 4.24.1, as the UI/UX review read it), so only the compositor's part is untested. S-7 can pass while the header bar's look breaks: no picture of it exists anywhere; a picture in the end-to-end run's desktop-shell weston would catch it. Tooltips: no test hovers; GTK parents the tooltip window to its native, so its CSS node is under the window's and inherits the `:root` tokens |
| **D69**, the other state selectors | No other slip. GTK's documentation marks only `:focus-visible` and `:focus-within` as set on ancestors "unlike CSS". `:hover` goes to every ancestor of the pointer's widget, as in CSS (`gtk_synthesize_crossing_events`, GTK 4.24.1), and every hover rule names a widget that never holds another of its kind. `:disabled` and `:backdrop` are the only states passed down to children (`GTK_STATE_FLAGS_DO_SET_PROPAGATE`), and every rule with them names its widget or hangs from `window`. `:active`, `:checked` and `:selected` pass to no child, and their rules name widgets (`button`, `switch`, `flowboxchild.tile`, a list row, a scrollbar's slider) that hold none of their own kind |
| **The shared test helper** | Its made-up themes are made up (no colour of theirs is in a stock theme); no committed test reads Omarchy's files |
| **The four unverified points** | Evidence for each: the tooltip tokens (above); the backdrop (above); a `[popups]` without `border-width` draws at `normal-border-width` in Omarchy's dropdowns, 1 px in every stock theme; the picker's frame is 3 px (CRV-05) |
