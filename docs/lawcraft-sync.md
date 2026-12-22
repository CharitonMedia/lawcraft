# LawCraft and WordCraft: what LawCraft changes in WordCraft's files

LawCraft is WordCraft plus the legal add-in (`crates/law`, `crates/law-ui`, `crates/law-docx`)
and a thin proof facade (`crates/proof`). Once a week `.github/sync/sync.sh` merges WordCraft's
**newest release tag** (highest `vX.Y.Z`). LawCraft's own crates never conflict; the conflicts
come from the lines LawCraft changes inside WordCraft's files. This page lists every such file,
why LawCraft changes it, and what happens when a merge conflicts there.

A file **not on this list** must have no LawCraft edits. `sync.sh` fails the sync when a
conflicting path is missing from the list below (backtick-wrapped paths and `assets/app-icon/*`).

**Fixed by the sync on its own** means `sync.sh` resolves the conflict and the sync's gate still
has to pass before anything is pushed. **By hand** means the sync stops, opens the "Weekly
WordCraft sync needs attention" issue and assigns it; the fix is to take WordCraft's version and
add LawCraft's lines back where WordCraft now keeps that code.

Last checked against WordCraft `v0.21.0` (`261c6192c03d90fe6de6ca2ccd4beae37f865159`), 2026-12-22.
LawCraft version: **1.1.3**. **44** modified WordCraft files under `crates/` and `apps/`
(the limit is fewer than 45). New LawCraft-owned files are excluded from that count.
The obsolete `crates/metafile` is removed: LawCraft has no users; upstream now uses `craft-metafile`.
All craft-libs dependencies, including the proof facade, use
`21804e1e7e523b7d17d6ad6b80d401eee3e14320`; law-ui reaches craft-libs only through the `craft`
facade (its pickers), at the workspace's pin.

LawCraft-owned **new** modules (not WordCraft files; they do not appear in
`--diff-filter=M`) hold the bulk: `crates/engine/src/{hooks,lint,update,tests_law,tests_hooks,
ribbon_addins,file_access_automation,io_open}.rs`, `session/modules.rs`,
`cmd/{tracked_edit,file_open,core_wraps,update,citations/toa_law}.rs`,
`crates/pdf/src/{extract,import,searchability,law_tests}.rs`,
`crates/ui-egui/src/{addins,update,law_tests,app/pdf_import_ui}.rs`,
`apps/wordcraft-cli/src/{law_cli,session_boot,update_check,law_tests}.rs`,
`apps/wordcraft/src/{update_check,update_install}.rs`, plus `crates/law*`, `crates/proof`.

## Fixed by the sync on its own

| Files | Why LawCraft changes them | Fix |
|---|---|---|
| `README.md`, `NOTICE` | LawCraft's own | LawCraft's version |
| `Cargo.lock` | LawCraft's crates | WordCraft's version; `cargo metadata` adds LawCraft's crates back |
| `packaging/windows/package.ps1`, `packaging/windows/wordcraft.wxs` | LawCraft's own MSI: `lawcraft.exe`, its own UpgradeCode, Program Files\LawCraft | LawCraft's version |
| `packaging/macos/package.sh` | `LawCraft.app` and `lawcraft-*` file names | WordCraft's version, renamed by `.github/sync/known_fixes.py` |
| `packaging/linux/nfpm.yaml` | `com.charitonmedia.lawcraft.*` and `doc/lawcraft` paths (match `package.sh` staging) | WordCraft's version, renamed by `known_fixes.py` |
| `.github/workflows/windows-arm64.yml` | Install folder `LawCraft`, `lawcraft.exe`, `lawcraft-cli.exe` | WordCraft's version, renamed by `known_fixes.py` |
| `.github/workflows/packaging-lint.yml` | WordCraft's installer-policy job checks WordCraft's MSI only; its Nightly source-contract job checks WordCraft's Nightly pipeline (app id, icons, signing), which runs only in WordCraft's repository | WordCraft's version, limited to WordCraft's repository by `known_fixes.py` |
| `.github/workflows/release.yml` | LawCraft publishes its own releases (`build-release.yml`, its own permissions and schedule) | LawCraft's version |
| `docs/architecture.md` | The `law`, `law-ui`, `law-docx`, and `proof` rows in the crate table | WordCraft's version; LawCraft rows added by `known_fixes.py` / hand |
| `docs/file-format-parity.md` | LawCraft opens PDFs as editable copies | WordCraft's version with LawCraft's PDF open row, by `known_fixes.py` |

## By hand

### Name, icon and app id (rename only)

`ATTRIBUTION.md`, `ROADMAP.md`, `apps/wordcraft/src/default_apps.rs`,
`apps/wordcraft/src/main.rs` (window title, app id, law install / update thin hooks),
`assets/app-icon/*`, `crates/control-key/src/lib.rs`, `crates/mcp/src/server.rs`
(shared `craft_mcp_server::Server`, LawCraft serverInfo + automation tools backend), `packaging/icons.sh`, `packaging/linux/*`,
`packaging/macos/Info.plist.in`, `packaging/windows/sign.ps1`. Candidates for
`known_fixes.py` the first time one conflicts.

### Workspace and tooling

`Cargo.toml` (law / law-ui / law-docx / proof path deps), `xtask/src/layers.rs` (layer table), `xtask/src/main.rs` (`law` joins the WASM test
exclusions: its `proptest` dev-dependency does not build for wasm32),
`.gitignore`, `.github/sync/sync.sh`, `.github/sync/known_fixes.py`,
`.github/sync/check_sync_list.py`, `.github/workflows/sync.yml`,
`.github/workflows/build-release.yml`, `.github/workflows/sonarcloud.yml`,
`.github/release/stamp_version.py`. LawCraft deletes WordCraft's `.github/dependabot.yml`.

### Doc model fields LawCraft needs (cannot move)

- `crates/doc/src/para.rs` — `Paragraph::proof_text` for court-check offsets (law proofing).
- `crates/doc/src/section.rs` — `page_num_prefix` on section properties.
- `crates/doc/src/settings.rs` — `doc_vars` storage used by appendix prefix persistence.

### Engine: add-in platform, hooks, I/O (thin hooks; bodies in LawCraft-owned modules)

`crates/engine/Cargo.toml` (law-docx, sha2), `crates/engine/src/lib.rs` (hooks / lint / update
mods, `replaces_document` side-channel), `crates/engine/src/prefs.rs` (`modules`),
`crates/engine/src/session.rs`, `crates/engine/src/session/documents.rs`,
`crates/engine/src/session/snapshot.rs`, `crates/engine/src/session/lifecycle.rs`
(`core_wraps` + `install_commands`; bulk in `session/modules.rs`),
`crates/engine/src/session/layout.rs` (scoped proof-module guard),
`crates/engine/src/ribbon.rs` (add-in tab fields; bulk in `ribbon_addins.rs`),
`crates/engine/src/cmd.rs` (`tracked_edit` / `file_open` / `update` / `core_wraps` mods),
`crates/engine/src/cmd/options.rs` (modules prefs commands),
`crates/engine/src/cmd/file.rs` (reported open + export-check findings; `finish_open` retains zoom, Markdown source and password; save returns `findings` and `rewritten`),
`crates/engine/src/cmd/text/autoformat.rs` (`hooks::run_on_text_autoformat` mid-function;
undo timing requires the call site here),
`crates/engine/src/cmd/references/toc.rs` (section page prefix + update-fields hook),
`crates/engine/src/cmd/citations/generated.rs` (no generator in-repo; thin TOA hooks to
`toa_law.rs` — `ENTRY_STYLE` pub + `include_mark` / `format_pages`),
`crates/engine/src/io.rs` (PDF in `OPEN_EXTS`, `OpenedDocument` re-exports; bulk in `io_open.rs`;
one-line `law-docx` page-prefix apply on read).

`crates/mcp/src/tests/oracle.rs` keeps the pre-migration comparison server at LawCraft's shipped identity; its protocol implementation stays unchanged.

### PDF import / searchability surface

`crates/pdf/Cargo.toml`, `crates/pdf/src/lib.rs` (`mod import` / `searchability` / extract
re-exports). Implementation lives in LawCraft-owned `import.rs`, `extract.rs`,
`searchability.rs`.

### UI: add-ins, updater, PDF import, rebrand (thin hooks into `addins.rs` / `update.rs`)

`crates/ui-egui/src/lib.rs`, `crates/ui-egui/src/app.rs`,
`crates/ui-egui/src/app/commands.rs` (intercept / decorate_run / update request hooks),
`crates/ui-egui/src/app/files.rs`, `crates/ui-egui/src/app/frame.rs`,
`crates/ui-egui/src/app/prefs.rs`, `crates/ui-egui/src/backstage.rs`,
`crates/ui-egui/src/control/handler.rs` (`invoke_automation`),
`crates/ui-egui/src/file_dialogs.rs`, `crates/ui-egui/src/i18n.rs` (rebrand helpers),

`crates/ui-egui/src/options.rs` (File › Options › Add-ins and each add-in's page, as custom pages
of the preferences page), `crates/ui-egui/src/prefs.rs` (`update_prefs` in the saved settings),
`crates/ui-egui/src/os_window.rs` (LawCraft's app id), `crates/ui-egui/src/window_ui.rs`.

### Apps / CLI

`apps/wordcraft/Cargo.toml`, `apps/wordcraft-cli/Cargo.toml`,
`apps/wordcraft-cli/src/main.rs` (mods + thin `with_law` / update dispatch; bulk in
`law_cli.rs`, `session_boot.rs`, `update_check.rs`), `apps/wordcraft-cli/src/tests.rs` (the
`update` subcommand's row in the agent-reach table).

### Docs LawCraft adds or extends

`docs/law.md`, `docs/desktop-updates.md`, `docs/lawcraft-sync.md`, `docs/pdf-import.md`,
`docs/gaps.md` (PDF import / law notes).

## In LawCraft's own crates, tied to WordCraft

- `crates/law-ui/Cargo.toml` pins `craft-ui` at the same craft-libs rev as `crates/ui-egui/Cargo.toml`.
- `crates/proof` re-exports craft-proof (same rev as WordCraft) and adds `ModuleEn` plus a
  scoped `enter_session_module` guard (layout / Review proofing only; never a lasting TLS default).
- `crates/law-docx` owns appendix prefix package I/O; engine depends on it for two hooks only.
- `crates/law` registers commands, export checks, TOA/passim helpers, and AutoFormat wraps via
  `install` / `core_wraps`.
- Regression tests live in `crates/law*`, `crates/*/law_tests.rs`, `crates/engine/src/tests_hooks.rs`,
  `apps/wordcraft-cli/tests/law_*.rs`, `crates/ui-egui/tests/law_control_automation.rs`,
  `crates/law/tests/page_num_prefix.rs` covers appendix prefix OOXML (law-docx hooks; no WordCraft file edit).

## Making the list shorter

Each entry that moves out of a WordCraft file into `crates/law*` (or a new LawCraft-owned
module wired by one `mod` / one call) stops conflicting. Prefer hooks and `install_commands` /
`core_wraps` for behaviour that does not need a WordCraft struct field. Struct fields LawCraft
needs (for example `SectionProps::page_num_prefix`) stay where they are.

## Rust toolchain

`rust-toolchain.toml` is LawCraft's own file. It pins Rust 1.99.1 so a newer stable clippy cannot fail LawCraft's CI on WordCraft files LawCraft never edits (Rust 1.100's clippy flagged `crates/formats/src/latex/tests.rs` in WordCraft v0.18.1). When a WordCraft release needs a newer Rust, the sync's gate fails on the toolchain; bump the pin then.

## Exact upstream-file inventory

This inventory lists every modified, deleted or renamed WordCraft file at the baseline above.
LawCraft-owned additions are described separately above. The code-file count includes manifests.

| Change | Path |
|---|---|
| Deleted | `.github/dependabot.yml` |
| Modified | `.github/workflows/packaging-lint.yml` |
| Modified | `.github/workflows/release.yml` |
| Deleted | `.github/workflows/sonarcloud.yml` |
| Modified | `.github/workflows/windows-arm64.yml` |
| Modified | `ATTRIBUTION.md` |
| Modified | `Cargo.lock` |
| Modified | `Cargo.toml` |
| Modified | `NOTICE` |
| Modified | `README.md` |
| Modified | `ROADMAP.md` |
| Modified | `apps/wordcraft-cli/Cargo.toml` |
| Modified | `apps/wordcraft-cli/src/main.rs` |
| Modified | `apps/wordcraft-cli/src/tests.rs` |
| Modified | `apps/wordcraft/Cargo.toml` |
| Modified | `apps/wordcraft/src/default_apps.rs` |
| Modified | `apps/wordcraft/src/main.rs` |
| Deleted | `assets/app-icon/hicolor/128x128/apps/ai.storyteller.wordcraft.png` |
| Deleted | `assets/app-icon/hicolor/16x16/apps/ai.storyteller.wordcraft.png` |
| Deleted | `assets/app-icon/hicolor/24x24/apps/ai.storyteller.wordcraft.png` |
| Deleted | `assets/app-icon/hicolor/256x256/apps/ai.storyteller.wordcraft.png` |
| Deleted | `assets/app-icon/hicolor/32x32/apps/ai.storyteller.wordcraft.png` |
| Deleted | `assets/app-icon/hicolor/48x48/apps/ai.storyteller.wordcraft.png` |
| Deleted | `assets/app-icon/hicolor/512x512/apps/ai.storyteller.wordcraft.png` |
| Deleted | `assets/app-icon/hicolor/64x64/apps/ai.storyteller.wordcraft.png` |
| Deleted | `assets/app-icon/hicolor/scalable/apps/ai.storyteller.wordcraft.svg` |
| Modified | `assets/app-icon/wordcraft-1024.png` |
| Modified | `assets/app-icon/wordcraft-macos-512.png` |
| Modified | `assets/app-icon/wordcraft.icns` |
| Modified | `assets/app-icon/wordcraft.ico` |
| Modified | `assets/app-icon/wordcraft.svg` |
| Modified | `crates/control-key/src/lib.rs` |
| Modified | `crates/doc/src/para.rs` |
| Modified | `crates/doc/src/section.rs` |
| Modified | `crates/doc/src/settings.rs` |
| Modified | `crates/engine/Cargo.toml` |
| Modified | `crates/engine/src/cmd.rs` |
| Modified | `crates/engine/src/cmd/citations/generated.rs` |
| Modified | `crates/engine/src/cmd/file.rs` |
| Modified | `crates/engine/src/cmd/options.rs` |
| Modified | `crates/engine/src/cmd/references/toc.rs` |
| Modified | `crates/engine/src/cmd/text/autoformat.rs` |
| Modified | `crates/engine/src/io.rs` |
| Modified | `crates/engine/src/lib.rs` |
| Modified | `crates/engine/src/prefs.rs` |
| Modified | `crates/engine/src/ribbon.rs` |
| Modified | `crates/engine/src/session.rs` |
| Modified | `crates/engine/src/session/documents.rs` |
| Modified | `crates/engine/src/session/layout.rs` |
| Modified | `crates/engine/src/session/lifecycle.rs` |
| Modified | `crates/engine/src/session/snapshot.rs` |
| Modified | `crates/mcp/src/server.rs` |
| Modified | `crates/mcp/src/tests/oracle.rs` |
| Modified | `crates/pdf/Cargo.toml` |
| Modified | `crates/pdf/src/lib.rs` |
| Modified | `crates/ui-egui/src/app.rs` |
| Modified | `crates/ui-egui/src/app/commands.rs` |
| Modified | `crates/ui-egui/src/app/files.rs` |
| Modified | `crates/ui-egui/src/app/frame.rs` |
| Modified | `crates/ui-egui/src/app/prefs.rs` |
| Modified | `crates/ui-egui/src/backstage.rs` |
| Modified | `crates/ui-egui/src/control/handler.rs` |
| Modified | `crates/ui-egui/src/file_dialogs.rs` |
| Modified | `crates/ui-egui/src/i18n.rs` |
| Modified | `crates/ui-egui/src/lib.rs` |
| Modified | `crates/ui-egui/src/options.rs` |
| Modified | `crates/ui-egui/src/os_window.rs` |
| Modified | `crates/ui-egui/src/prefs.rs` |
| Modified | `crates/ui-egui/src/window_ui.rs` |
| Modified | `docs/architecture.md` |
| Modified | `docs/file-format-parity.md` |
| Modified | `docs/gaps.md` |
| Modified | `packaging/icons.sh` |
| Renamed | `packaging/linux/ai.storyteller.wordcraft.desktop` → `packaging/linux/com.charitonmedia.lawcraft.desktop` |
| Renamed | `packaging/linux/ai.storyteller.wordcraft.metainfo.xml.in` → `packaging/linux/com.charitonmedia.lawcraft.metainfo.xml.in` |
| Renamed | `packaging/linux/ai.storyteller.wordcraft.mime.xml` → `packaging/linux/com.charitonmedia.lawcraft.mime.xml` |
| Modified | `packaging/linux/nfpm.yaml` |
| Modified | `packaging/linux/package.sh` |
| Modified | `packaging/macos/Info.plist.in` |
| Modified | `packaging/macos/package.sh` |
| Modified | `packaging/windows/package.ps1` |
| Modified | `packaging/windows/sign.ps1` |
| Modified | `packaging/windows/wordcraft.wxs` |
| Modified | `xtask/src/layers.rs` |
| Modified | `xtask/src/main.rs` |

## v0.21.0 merge rules

WordCraft v0.21.0 added the Normal template paths (`Session::normal_document`), metric font notices
in CLI convert/save, the `defaultFileLocation` option, comment focus cleanup, and split the file
panels into `file_panel_queue`. Take WordCraft's file, then restore LawCraft's hooks where the new
code keeps the same job:

- Workspace: keep the `law`, `law-docx`, `law-ui` and `proof` path crates. Every craft-libs
  dependency, including `crates/proof/Cargo.toml` and `crates/law-ui`'s `craft` facade, uses
  v0.21.0's rev `21804e1e7e523b7d17d6ad6b80d401eee3e14320`; keep WordCraft's egui fork pins.
- Engine: keep `cmd.rs`'s `core_wraps`, `file_open` and `update` modules and `defaults` module;
  `cmd/file.rs` opens through `file_open::finish_open`, exports add active-document findings, and
  saves return `findings` and `rewritten` alongside v0.21.0's result fields; `cmd/file_open.rs`
  uses `Session::normal_document` (the old free function moved in v0.21.0); `cmd/options.rs`
  documents and accepts v0.21.0's panes and params including `defaultFileLocation`, plus `addins`,
  `addin:<id>` and `modules`; the hooks in `hooks.rs`, `session/modules.rs`, `io.rs`, `toc.rs` and
  `autoformat.rs` stay at the v0.21.0 call sites.
- CLI: keep `run_convert`'s `report_if_ok` before saving and v0.21.0's metric notices for PNG/PDF;
  keep the LawCraft CLI modules (`law_cli`, `session_boot`, `update_check`), `with_law`, module
  startup and the `update` subcommand.
- Desktop app: keep `pump_file_panels` and v0.21.0's dialog window queue; in `logic_pass` keep
  `update::handle_quit` and the `worker_busy` close gate; at startup keep
  `update_check::install_addin` before `with_settings`, `ensure_module_on` after it and
  `update_check::wire` before the normal-document startup path; keep `LawCraft` names, id, crash
  name and legal add-in/updater hooks; WordCraft's updater stays off.
- UI: `app/commands.rs` keeps `replaces_document`, `before_user_run`, `decorate_run`, `execute`
  interception and update command hooks alongside v0.21.0's empty-comment focus cleanup;
  `ui-egui/src/lib.rs` keeps LawCraft's `addins`, `pdf_import_report`, `addins_out`, `addin_picks`
  and updater fields alongside `file_panel_queue`; the add-in/PDF/updater hooks in the other UI
  inventory files stay wired.
- Docs and packaging: keep LawCraft's `ROADMAP.md` and `docs/gaps.md` sync notes alongside
  v0.21.0's content, LawCraft's `release.yml` and `rust-toolchain.toml`; never restore translation
  catalogs, `.github/dependabot.yml` or `sonarcloud.yml`.

## v0.20.2 merge rules

WordCraft v0.20.0 brought its interface port (the craft framework: app shell, preferences page,
dialog host, host file service, close guard). Take WordCraft's file, then put LawCraft's hooks
back where the new code keeps the same job:

- Options: `addins` and `addin:<id>` are custom pages of the preferences page
  (`OptionsModel::custom_page`); an add-in page draws in egui, so a measuring run draws it under
  its own ids, invisible (`addin_body`). Leaving an add-in page still asks it to save.
- File page: Check for updates under About; `update::bar` draws over the page (the shell's top
  slots are not drawn under a page); elsewhere it is the `lawcraftUpdate` top slot.
- Close: Save Changes is the close guard (`begin_closing`); the update check it holds back runs
  in `finish_closing`, and Don't Save approves the revision in `discard_for_guard`.
- Files: add-ins keep `FileDialogRequest`, turned into a `PickRequest` for the host file service.
- Desktop: `install_addin` before `with_settings`, `ensure_module_on` after it; the update quit
  gates in `App::logic_pass`. The window name and app id come from `os_window`, rebranded with
  `i18n::rebrand`.
- law-ui reaches craft-libs through the `craft` facade only (pickers are `craft::ui::pickers::Select`).
- The appendix's TOC title (WordCraft's TOC Heading, on Heading 1's theme font) takes the
  contents section's typeface, so it passes the profile's typeface check.

## v0.19.1 merge rules

Take WordCraft's implementation, then restore LawCraft's thin hooks at the new call sites.
Never restore translation catalogs. Keep WordCraft's startup updater disabled through
`update::take_over_wordcraft_updates`; LawCraft's updater retains its own release source.
Keep the `wordcraft` MCP info name, `LawCraft` title and LawCraft repository website URL.
The automation wrapper belongs inside the shared core's tools backend, including resource calls.
TOA passim counts physical pages and prints upstream's formatted labels. Both the upstream
`docx` → `formats` layer ordering and LawCraft's `law-docx` → `docx`, `ui-egui` → `law-ui`
ordering are required. Keep `addins` and `addin:<id>` alongside upstream's options panes.

## v0.19.1 validation

The 2026-11-28 merge ran `cargo xtask ci` with Rust 1.99.1, language data from
`e56d26244bbac099bfd42e23fb12f78a4be418a7` and fonts from
`b076417b5880bd4154bd22f00695b1d28c6bea83`. Formatting and clippy passed; nextest ran
all selected tests with `--no-fail-fast`: 5,807 passed, one failed, 10 skipped.
The sole failure, `wordcraft-pdf::tests::chart_and_equation_text_keep_their_pdf_bytes`,
also fails identically on unmodified WordCraft v0.19.1 with the same environment:
the ToUnicode set lacks U+1D465 (mathematical italic x). This is the merge PRD's
permitted baseline exception, not a green full-gate result.

Because `xtask ci` stops at the failing test, its remaining checks ran separately:
`cargo xtask i18n-report`, `cargo xtask language`, `cargo test --workspace --doc`,
`cargo xtask assets`, `cargo xtask layers` and `cargo xtask wasm`; all passed.
Layers checked 22 crates with no violations; WASM checked 17 crates. Real CLI MCP
smokes exercised all-tool discovery, legal command/resource access and an appendix
prefix save/open/resave round trip; the merged Options screen was inspected headlessly.

## v0.20.2 validation

The 2026-12-07 merge ran the `cargo xtask ci` steps with Rust 1.99.1, language data from
`217f4130d7d3dbb21a160f23f6b0021918906cc0` and no `CRAFT_FONTS_DIR`, in a sandbox that runs
as root. Formatting, clippy (`-D warnings`), `i18n-report`, `language`, `assets`, `layers`
(no violations), `wasm` (18 crates, 10 test crates) and `cargo test --workspace --doc` passed.
nextest with `--no-fail-fast`: 7,113 run, 7,102 passed, 11 failed, 5 skipped. All 11 come
from the environment, not the merge:

- 8 `wordcraft-law-ui::law_settings` tests make a settings file read-only to force a save
  failure; root writes it anyway. All 26 `law_settings` tests pass as a non-root user.
- `wordcraft-ui-egui::options::tests::folder_settings_have_apply_and_clear` needs an Arabic
  font, which CI gets from craft-fonts.
- `wordcraft-pdf::tests::mixed_rtl_ltr_text_extracts_correctly` fails the same way on
  unmodified WordCraft in this sandbox.
- `wordcraft-cli::it reproducible_pdf::a_pinned_epoch_dates_the_file_and_not_the_edits_in_it`
  depends on the sandbox's time zone.

CI with craft-fonts is the gate of record for these.

## v0.21.0 validation

The 2026-12-22 merge ran the `cargo xtask ci` steps with Rust 1.99.1, language data from
craft-i18n, `CRAFT_FONTS_DIR` at craft-fonts, as a non-root user. Two merge fixes were made along
the way: `cmd/file_open.rs`'s reported-open path now applies the Normal template to plain-text and Markdown imports, as v0.21.0's `read_document`
does (#4237), and the add-in module toggles in `cmd/options.rs` moved into an `apply_modules`
helper so clippy's cognitive-complexity limit (30) passes without an `allow`.

Formatting, clippy (`-D warnings`), `i18n-report`, `language`, `assets` (415 files attributed),
`layers` (23 crates, no violations), `wasm` (18 crates, 10 test crates) and
`cargo test --workspace --doc` passed. nextest with `--no-fail-fast`: 7,363 run, 7,362 passed,
1 failed, 8 skipped. The failure also reproduces on unmodified WordCraft v0.21.0:

- `wordcraft-ui-egui::previews::tests::symbol_thumbnails_read_in_the_strips_real_tiles` fails
  (`is a speck: 7.5 pt wide in a 24 pt tile`) fails the same way on unmodified WordCraft v0.21.0
  (`261c6192c`) in a clean v0.21.0 worktree in this environment.

## Revision history

| Date | Change |
|---|---|
| 2026-12-22 | Merge WordCraft v0.21.0; Normal template paths, metric font notices, file panel queue and default file location kept alongside LawCraft save/export findings, add-in pages, PDF import, updater and proofing hooks; craft-libs 21804e1e; 44-file inventory; version 1.1.3. |
| 2026-12-07 | Merge WordCraft v0.20.2 (interface port): add-in pages, updater bar, close guard and file picks moved onto the craft framework; law-ui on the `craft` facade; 44-file inventory. |
| 2026-11-28 | Merge WordCraft v0.19.1; shared MCP core, refreshed craft-proof facade and exact 41-file code inventory; version 1.1.1. |
| 2026-11-17 | v0.18.1 Pass 3: session-scoped proofing module and thin LawCraft hooks. |
