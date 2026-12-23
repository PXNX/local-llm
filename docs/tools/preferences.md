# Preferences / Setup

**GUI:** Preferences / Setup (navigation), and Settings for advanced options ·
**Code:** `src/gui/src/app/preferences.rs`, `src/gui/src/app/settings_page.rs`, `src/gui/src/config.rs`

Two settings files, nothing private in git:

## General settings - `%APPDATA%\local-llm-gui\config.json`

Set `LOCAL_LLM_GUI_CONFIG` to use another file (tests and `MOCK_MODE` runs do this). It stores:

- `repo` - the checkout the GUI uses;
- `page` - the last page, `forms` - every flow form's last state;
- `presets` and `prompt_history` - named form presets and recent prompts per flow;
- `run_history`, `step_times`, `benchmarks`, `bench_speed_factor` - queue history, ETA data and
  benchmark results;
- `workspaces`, `active_workspace`, `recent_workspaces` - the workspace registry;
- `preferences` - app-wide defaults (below);
- `sounds`, `dark`, `models_tab` and the old model-folder migration fields.

Writes are atomic (temp file + rename), so a crash never leaves a half-written config.

## Per workspace - `<workspace>/.local-llm/workspace.json`

Each workspace keeps its own settings in its folder: `assets_dir` (import), `exports_dir`
(renders/exports), `notes`, `edit_mode` (`approval`, `auto`, `assisted`) and its own
`preferences` that override the general ones.

## Preferences page

- **General settings** - default import/export folders, autosave projects, auto-open output,
  hardware acceleration, proxy previews, show advanced flows, and a shortcut to the settings
  file's folder.
- **Workspaces** - create, activate, open or remove workspaces.
- **Workspace settings** - edit the active workspace's file.
- **Setup & maintenance** - run setup, open the app data folder, rescan models.

## App preferences

`Preferences` (in `config.rs`): `default_import_dir`, `default_export_dir`, `autosave_projects`
(default on), `show_advanced_flows` (off), `hw_accel` (on), `preview_proxy` (off),
`auto_open_output` (off).

The separate **Settings** page holds the advanced provider/model/runtime settings, the MCP
server manager and provider connection tests; the Coding / LLM page holds the local coding
profiles (see [coding.md](coding.md)).
