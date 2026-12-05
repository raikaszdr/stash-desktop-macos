# Stash desktop — faithful Windows → macOS (Apple Silicon) port Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Make `raikaszdr/stash-desktop-macos` (fork of `rawnaldclark/stash-desktop`, Stash desktop) build, run, play audio, and keep its Stash Account + sync + library features working on macOS Apple Silicon (`aarch64-apple-darwin`, M1), with **everything identical to the Windows build as far as possible** and no redesign.

**Architecture:** No application-logic changes. The Rust core is already portable with all Windows APIs `#[cfg(windows)]`-gated; this port only fixes Tauri macOS packaging/config, adds an `icon.icns`, and makes libmpv discovery work on macOS. Windows config is preserved via per-platform Tauri overrides.

**Tech Stack:** Rust (stable ≥1.85, edition 2024), Tauri 2, SvelteKit + npm, libmpv (client API 2.x, `libmpv.2.dylib`), Homebrew, Xcode Command Line Tools, GitHub CLI `gh`.

**Spec:** User request in-session: faithful Windows→macOS port, Apple Silicon, everything same, no questions, no mistakes, works alongside own Stash Account on phone + syncing library, etc. Current-state facts verified in `README.md`, `Cargo.toml`, `apps/desktop/src-tauri/tauri.conf.json`, `crates/stash-core/src/audio/{mod,mpv}.rs`, `crates/stash-core/src/{secrets,phone,durable}.rs`, `apps/desktop/src-tauri/src/media_controls.rs`.

## Global Constraints

- Preserve **GPL-3.0-or-later**; no license changes.
- **No behavior changes** on Windows; preserve existing `#[cfg(windows)]` paths; macOS changes are additive.
- Target **`aarch64-apple-darwin`** (Apple Silicon M1); build on macOS with Xcode CLT; no Intel cross-build required.
- **libmpv client API 2.x** required; `libmpv.2.dylib` on macOS; `STASH_MPV_LIBRARY` override preserved; `LIBRARY_ENV = "STASH_MPV_LIBRARY"`.
- **`STASH_ACCOUNTS=1`** compile-time flag preserved (`option_env!("STASH_ACCOUNTS")`, `crates/stashd/src/account.rs`); Stash Account, sync, secrets, phone transfer, library import/export code paths unchanged.
- Secrets: non-Windows fallback = owner-only file (unchanged). Phone MTP: no-op off Windows (unchanged). `durable::rename`: non-Windows `rename` + dir sync (unchanged).
- No auto-update, no new dependencies, no UI changes, no notarization requirement for local builds (document optional signing).

## Review Focus (uncovered failure modes)

1. macOS `bundle.resources` referencing missing `third_party/mpv/libmpv-2.dll` → **build fails**; must not reference Windows artifact on macOS. Verified fix via per-platform override; test = `cargo tauri build` succeeds.
2. `bundle.targets: ["nsis"]` only → **nothing built on macOS**; must become `app`/`dmg`/`all`. Test = `.app` + `.dmg` produced.
3. Missing `icon.icns` → **macOS bundle fails**; test = `icon.icns` exists + build passes.
4. libmpv not found at runtime on macOS → **no audio**; `find_library()` must find `libmpv.2.dylib` (`STASH_MPV_LIBRARY`, beside-exe, Homebrew). Test = `cargo test` audio tests run against brew `libmpv.2.dylib`, not silently skipped.
5. `souvlaki` macOS / `tray-icon` / `tauri-plugin-*` linking on Apple Silicon → **link errors**; test = `cargo check`/`cargo build` + `cargo tauri build` on arm64 succeeds.
6. Stash Account/sync on macOS relies on secrets fallback + `STASH_ACCOUNTS=1`; **no Windows-only path**; test = `cargo test` account/sync tests pass on macOS; manual note for phone sync unchanged.

---

### Task 1: Environment toolchain (no repo change)

**Files:** none (system).

- [ ] **Step 1: Verify Apple Silicon + Xcode CLT**

Run: `uname -m && xcode-select -p`
Expected: `arm64`, a Developer path.

- [ ] **Step 2: Install Rust (stable ≥1.85) and Node + libmpv**

```bash
brew install rust node mpv
```
(or `brew install rustup node mpv` + `rustup default stable`; `gh` already installed.)

- [ ] **Step 3: Verify**

```bash
cargo --version && rustc --version && node --version && npm --version
ls "$(brew --prefix mpv)/lib/libmpv.2.dylib"
```
Expected: versions print; `libmpv.2.dylib` exists.

- [ ] **Step 4: Authenticate git via gh for pushes (optional, not required to build)**

```bash
gh auth setup-git
```

### Task 2: Tauri macOS packaging config

**Files:**
- Modify: `apps/desktop/src-tauri/tauri.conf.json`
- Create: `apps/desktop/src-tauri/tauri.macos.conf.json`
- Create: `apps/desktop/src-tauri/tauri.windows.conf.json`
- Create: `apps/desktop/src-tauri/icons/icon.icns` (+ generated icon set)

**Interfaces:** Tauri 2 merges `tauri.<platform>.conf.json` over `tauri.conf.json`. `bundle.targets` `"all"`. macOS resource key for libmpv = none (not bundling); Windows keeps `libmpv-2.dll` resource.

- [ ] **Step 1: Edit base `tauri.conf.json`**

`"targets": ["nsis"]` → `"targets": "all"`; add `"icons/icon.icns"` to `bundle.icon`; **remove** `"resources"` from base `bundle`; keep `bundle.windows` (inert on macOS).

- [ ] **Step 2: Create `tauri.windows.conf.json`** (preserve current Windows behavior exactly)

```json
{ "bundle": { "resources": { "../../../third_party/mpv/libmpv-2.dll": "libmpv-2.dll" },
  "windows": { "nsis": { "installMode": "currentUser" }, "webviewInstallMode": { "type": "downloadBootstrapper" } } } }
```

- [ ] **Step 3: Create `tauri.macos.conf.json`** (macOS-specific, nothing Windows)

```json
{ "$schema": "https://schema.tauri.app/config/2", "bundle": { "category": "Music",
  "macOS": { "minimumSystemVersion": "11.0", "hardenedRuntime": true } } }
```
Add macOS `resources` for `libmpv.2.dylib` only if bundling (not in this port; libmpv via Homebrew/`STASH_MPV_LIBRARY`).

- [ ] **Step 4: Generate `icon.icns`** (needs Node; Tauri CLI generates full set incl. `.icns`, `.ico`, PNG sizes from `icons/icon.png`)

```bash
cd apps/desktop/src-tauri
npx @tauri-apps/cli@2 icon icons/icon.png
```

- [ ] **Step 5: Verify** `ls apps/desktop/src-tauri/icons/icon.icns` and `npx @tauri-apps/cli@2 info`.

### Task 3: macOS libmpv discovery (additive, no Windows change)

**Files:**
- Modify: `crates/stash-core/src/audio/mod.rs` (`find_library`)

**Interfaces:** `pub fn find_library() -> Option<PathBuf>`. Keep order: `STASH_MPV_LIBRARY` (must be a file) → beside `current_exe` → (macOS only) Homebrew `/opt/homebrew/lib/libmpv.2.dylib`, `/usr/local/lib/libmpv.2.dylib`, `/opt/homebrew/opt/mpv/lib/libmpv.2.dylib`, `/usr/local/opt/mpv/lib/libmpv.2.dylib`. `name` for `target_os="macos"` stays `libmpv.2.dylib`. Windows/`libmpv-2.dll` and Linux/`libmpv.so.2` unchanged.

- [ ] **Step 1: Add a unit test** `find_library_prefers_env_then_beside_then_brew` in `audio/mod.rs` tests (use temp dirs + `STASH_MPV_LIBRARY`; guard env mutation).
- [ ] **Step 2: Run** `cargo test -p stash-core audio::` Expected: FAIL (no brew fallback yet).
- [ ] **Step 3: Implement** macOS fallbacks in `find_library`.
- [ ] **Step 4: Run** `cargo test -p stash-core audio::` Expected: PASS. (No change to `Mpv::new` API-2.x check.)
- [ ] **Step 5: Point tests at brew libmpv**

```bash
export STASH_MPV_LIBRARY="$(brew --prefix mpv)/lib/libmpv.2.dylib"
```

### Task 4: Build the UI

**Files:** none (uses existing `apps/desktop/ui`).

- [ ] `cd apps/desktop/ui && npm install && npm run build` → produces `apps/desktop/ui/dist` (Tauri `frontendDist`). Expected: exit 0.

### Task 5: Build core + tests on Apple Silicon

- [ ] `cargo test` (workspace). Audio tests run if `STASH_MPV_LIBRARY` set to brew `libmpv.2.dylib`, else print SKIPPED; **rest must pass**.
- [ ] `cargo build --release`. Expected: arm64 binaries.

### Task 6: Tauri macOS app + dmg

**Files:** produced artifacts under `apps/desktop/src-tauri/target/release/bundle/` (or workspace `target/release/bundle/`).

- [ ] Build UI (Task 4). 
- [ ] `STASH_ACCOUNTS=1 STASH_MPV_LIBRARY=... npx @tauri-apps/cli@2 build` in `apps/desktop/src-tauri`. Expected: `target/release/bundle/macos/Stash.app` + `target/release/bundle/dmg/*.dmg`.
- [ ] Verify `lipo -info`/`file` shows arm64; `codesign --verify` (ad-hoc) OK; app launches; add music folder; plays; **Stash Account + phone sync paths unchanged**; `STASH_DB` honored.
- [ ] (Optional) sign + notarize with `APPLE_*` env for distribution — not required for local use; local right-click→Open if Gatekeeper prompts.

### Task 7: README + reproducible script (no behavior change)

**Files:** `README.md`, `scripts/build-macos.sh` (new, additive).

- [ ] Add a macOS build section mirroring the Windows one; document `brew install rust node mpv`, `STASH_MPV_LIBRARY`, `STASH_ACCOUNTS=1`, outputs, optional signing.
- [ ] Add `scripts/build-macos.sh`: install-check → `npm install`/`npm run build` UI → `cargo build --release` → `npx @tauri-apps/cli@2 build`. 
- [ ] Update status line: macOS Apple Silicon build supported.

### Task 8: Verification gate (no mistakes)

**REQUIRED SUB-SKILL:** superpowers:verification-before-completion.

- [ ] `cargo fmt --check`, `cargo clippy --all-targets`, `cargo test` (with `STASH_MPV_LIBRARY`) all green on arm64.
- [ ] `npx @tauri-apps/cli@2 build` produces `.app` + `.dmg`; `uname -m`=arm64; app launches; audio plays; account/sync intact.
- [ ] `git diff` shows only: 1 config edit + 2 new platform confs + `icon.icns` set + additive `find_library` + README + `scripts/build-macos.sh`. **No Windows-path regressions** (`cfg(windows)` blocks untouched; `tauri.windows.conf.json` restores exact prior Windows packaging).
- [ ] Commit on `macos-port`. (Push only if user asks.)

## Self-Review

1. **Spec coverage:** faithful port (no logic change) → Tasks 2–7; Apple Silicon → Tasks 1,5,6,8; everything-same → Global Constraints + Task 8 diff check; Stash Account + phone sync + library → Global Constraints + Review Focus 6 + Task 8; no-questions → linear; no-mistakes → Task 8 + verification skill. No gaps.
2. **Step scan:** each step one action + checkable result. 
3. **Type consistency:** `find_library() -> Option<PathBuf>`; `LIBRARY_ENV="STASH_MPV_LIBRARY"`; `name` `libmpv.2.dylib`; identifier unchanged; consistent across tasks.
4. **Review Focus:** 6 items; tests/verifications assigned (build success, icon, resource, libmpv, linking, account). 
5. **Proportion:** concise; no transcripts.

**My calls (not explicitly asked, sensible defaults):** `targets="all"`; per-platform Tauri conf split to not break Windows; `minimumSystemVersion 11.0` (Apple Silicon floor); don't bundle libmpv (Homebrew + env, no rpath surgery → no mistakes); local ad-hoc signing (notarization optional); commit on `macos-port`, not push.
