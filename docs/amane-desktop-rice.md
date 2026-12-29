# amane desktop rice: macOS-style look, glass, and file previews

This document explains the macOS-inspired desktop setup in this dotfiles repo:
where the pieces came from, what was ported, how they are wired into Nix, and
what is deliberately left out.

The two upstream references are cloned next to the repo for comparison (both
untracked):

- [`lickintosh`](https://github.com/kelian-4/lickintosh) — a macOS Tahoe-style
  Hybrid desktop for Hyprland built with Quickshell/QML plus a custom Hyprland
  plugin.
- [`suzuha`](https://github.com/MystiaFin/suzuha) — a Rust Wayland shell built
  with the `amane` library (originally configured for Niri). Our `config/amane`
  started from this shell, and it is the code upstream for new shell features.

`lickintosh` cannot be copied directly: it is QML and a C++/Hyprland plugin,
while amane is a Rust layer-shell shell with its own widget and compositor
APIs. Its **visual language and feature list** were used as the design target
and reimplemented with amane's APIs and Hyprland layer rules. `suzuha` is the
code reference because it uses the same `amane` framework.

## Quick map of what changed

| Area | Where | Summary |
| --- | --- | --- |
| Liquid-glass topbar | `config/amane/shaders/glass.wgsl`, `config/amane/src/glass.rs`, `config/amane/src/bar.rs` | Frosted bar shader over Hyprland layer blur (`amane-bar-blur`) |
| Spotlight removed | `config/amane/src/bar/system.rs`, `settings/`, `config/amane/settings` | No bar Spotlight icon; Vicinae is the launcher |
| Suzuha features | `config/amane/src/{mixer,devices,...}` | Per-app mixer, USB notifications, Neovim palette, oklch helpers |
| Wallpaper/lock ownership | `config/hypr/{autostart.lua,hypridle.conf,keybindings.lua}`, `config/swaync/config.json` | amane owns wallpaper and lock; hyprpaper/hyprlock removed |
| File managers | `home/file-managers.nix`, `pkgs/strata.nix`, `pkgs/maia.nix` | Strata (default + portal + FileManager1) and Maia (secondary) |
| Neovim palette | `config/nvim/lua/kiyo/utils/amane.lua`, `plugins/colorscheme.lua` | Opt-in Catppuccin palette from amane wallpaper colors |
| amane upgrade | `flake.nix`, `flake.lock`, `home/amane.nix` | amane input moved to 0.1.3; module cleaned up |
| NixOS services | `modules/nixos/desktop/hyprland.nix`, `modules/nixos/nix.nix` | GVfs enabled, Strata cache substituter added |

## 1. Liquid-glass top bar

lickintosh's menu bar is a translucent glass strip that picks up the wallpaper
behind it. amane draws the bar in a Wayland layer-shell window, so the blur is
split across two layers:

1. **Compositor blur** — the bar layer is named `amane-bar`
   (`LayerWindow::namespace` in `config/amane/src/bar.rs`), and
   `config/hypr/windows.lua` has:

   ```lua
   hl.layer_rule({
     match = { namespace = "amane-bar" },
     name = "amane-bar-blur",
     blur = true,
     ignore_alpha = 0,
   })
   ```

   Hyprland blurs whatever wallpaper is behind the layer.
2. **Frosted glass shader** — `config/amane/src/glass.rs` builds a full-width
   rectangle with `shaders/glass.wgsl`. The shader draws:
   - a theme-aware translucent fill (`LIGHT_FILL` 0.52 / `DARK_FILL` 0.42;
     the darker fill keeps text readable over bright wallpapers),
   - two slowly drifting wave bands mixed with a small amount of the theme
     accent (liquid refraction tint),
   - a narrow moving sheen,
   - a bright one-pixel outer rim, a softer inner rim, and a short bloom,
   - faint hash-based grain so large gradients do not band.

   `glass.rs` passes the fill color, accent, highlight color, bottom/top edge
   flag, highlight strength and tint strength as shader values. Fill and
   highlight strengths differ for light and dark themes.

The bar is enabled by `bar_transparent=true` in `config/amane/settings`
(labelled **Liquid glass bar** in **Settings → Status bar**). Turning it off, or
turning on `reduce_transparency`, falls back to the classic rounded opaque bar.
The shader is read at runtime from `~/.config/amane/shaders/glass.wgsl`, which
Home Manager symlinks to this repo.

### Other lickintosh-inspired bar work

- Dynamic black **notch** in the centre (`src/bar/notch.rs`,
  `bar_notch=true`) that expands for media, pomodoro and recording states;
  disable it in settings for a classic centre layout.
- Catppuccin Mocha palette with Blue accent and Lavender hover
  (`src/theme/scheme.rs`), pinned with `scheme=catppuccin` and
  `follow_wallpaper=false` in `config/amane/settings`.
- Workspace numbers, compact pills, notification badge, battery/memory rings,
  Wi-Fi/Bluetooth state and Control Center button already in the bar.
- `runtime_speed` / motion values and bar geometry tuned in `bar.rs`
  (`bar_height=34`, notch height 26).

### Spotlight icon removed

`bar_spotlight` was removed from:

- the bar's right-side system cluster (`src/bar/system.rs`),
- the default settings table (`src/settings/store.rs`),
- the bar settings page (`src/settings/pages/bar.rs`),
- `config/amane/settings`.

Vicinae remains the primary launcher and clipboard manager
(`ALT + SPACE`, `SUPER + V`; its own window uses its liquid-glass material
in `home/vicinae.nix`). amane's launcher still exists for its command palette
and tmux project picker and can be shown with `amane ipc call launcher` if
bound.

## 2. Features ported from suzuha

The shell already shared most of suzuha's structure (bar, control centre,
utility panel, power menu, floating widgets, converter, pomodoro, recorder,
wallpaper picker/shuffle, lock screen, settings, theme integrations). These
missing pieces were copied/wired back:

- **Per-app volume mixer** — `src/mixer.rs`, `src/mixer/entry.rs`,
  `src/mixer/slider.rs`. Uses amane 0.1.3's per-app `AudioApp` API to show the
  speaker volume plus a slider and mute button for each playing app. Open with
  `amane ipc call mixer`, the launcher's **Mixer** command, or
  `SUPER + SHIFT + M`. Default `pulseaudio` remains installed for the `pactl`
  recording path; the mixer itself uses amane's Audio API.
- **USB device notifications** — `src/devices.rs`. Runs
  `udevadm monitor --udev --property --subsystem-match=usb/usb_device` and
  sends `notify-send` when USB devices are added/removed (startup devices are
  ignored). Started from `src/main.rs`.
- **Neovim palette integration** — `src/integrations/neovim.rs` plus the
  consumer in `config/nvim/` (see below). Off by default
  (`integration_neovim=false`).
- **OKLCH color helpers** — `src/theme/oklch.rs`, used for perceptual theme
  adjustments.
- **App icon lookup** — `src/app_icon.rs`, shared by launcher result rows and
  the mixer.
- **Launcher Mixer command** — `Kind::Mixer` in
  `src/overlay/launcher.rs` / `results.rs`, with its toggle in the launcher
  settings page.
- **Mixer settings entries** and the `integration_neovim` entry in the
  integrations settings page. The integrations description was updated to
  mention that this repo's Neovim config reads `nvim-palette.lua`.

### Wallpaper picker and shuffle

Suzuha's wallpaper implementation was already present and is what this repo
uses:

- `src/wallpaper/picker.rs` reads images from a configurable folder (default
  `~/Pictures/Wallpapers`), with folder and transition settings in
  **Settings → Wallpaper**.
- Selection is persisted in `~/.local/state/amane/wallpaper-selection`.
- Transitions are circle, fade or instant (`wallpaper_transition`); wallpaper
  colors can drive the palette unless `follow_wallpaper=false`. The toggle is
  exposed once, as **Follow wallpaper colors** under **Settings → Colors**
  (the duplicate "Update colors with wallpaper" row on the Wallpaper page was
  removed in the UI audit).
- The active `~/Pictures/Wallpapers` folder holds three 6K macOS wallpapers
  downloaded from
  [`trofimovby/macOS-Wallpapers`](https://github.com/trofimovby/macOS-Wallpapers):
  `macos-sonoma-dark.jpg` (6016×6016), `macos-sequoia-dark.jpg` (6016×6016)
  and `macos-tahoe-beach-dusk.png` (6016×3384, currently selected). These are
  user files outside this repo and are not tracked in git; the picker shows
  all three plus its thumbnails on the desktop.
- `src/wallpaper/shuffle.rs` is an interval-based random shuffle
  (`wallpaper_shuffle`, off by default, default interval 30 minutes); picker
  IPC is `amane ipc call wallpaper` with `toggle`/`show`/`hide`.
- Bind it with `SUPER + SHIFT + W`.

### Lock screen

amane's `src/lock_screen/` listens to logind (so `loginctl lock-session`, lid
close and hypridle trigger it) and uses PAM's `login` service. It reuses the
wallpaper and palette.

To avoid two lockers fighting:

- After a `nixos-rebuild switch`, rebuild and restart the shell
  (`amane compile && amane restart`) before locking. A shell process started
  before the switch keeps its old glibc and cannot `dlopen` the new
  `pam_unix.so` (`version 'GLIBC_2.43' not found`), so every password fails
  with "Wrong password" even though the hash is unchanged. Restarting aligns
  the shell with the current PAM/glibc store paths.
- `hyprlock` is removed from `home/hyprland.nix` and `home/hyprland.nix`'s
  config-disabling list no longer references `hyprlock.conf`;
  `config/hypr/hyprlock.conf` was deleted.
- `modules/nixos/security.nix` no longer defines `pam.services.hyprlock`.
- `config/hypr/hypridle.conf` keeps idle timing but `lock_cmd =
  amane ipc call lock`.
- `config/swaync/config.json`'s lock button (if swaync is ever re-enabled)
  calls `amane ipc call lock`.
- `SUPER + SHIFT + L` calls `amane ipc call lock`.

`hyprpaper` was removed from `home/hyprland.nix` and
`config/hypr/autostart.lua`; amane's wallpaper layer is the only wallpaper
renderer.

### Neovim palette consumer

Neovim config lives in `config/nvim` (Lua, lazy.nvim). The new consumer:

- `lua/kiyo/utils/amane.lua` reads `~/.local/state/amane/nvim-palette.lua`
  (the file `src/integrations/neovim.rs` writes). It exposes `read()` and
  `watch()`. `watch()` uses `uv.new_fs_event` on the state directory because
  amane replaces the file by atomic rename, debounces changes 80 ms, and keeps
  the watcher handles reachable.
- `lua/kiyo/plugins/colorscheme.lua` applies the exported Catppuccin-shaped
  palette via `catppuccin`'s `color_overrides`, sets `background` from
  `palette.light`, and re-applies when the file changes (guarded against
  re-entrancy). Without the file, stock Catppuccin behavior is unchanged.
- `lua/kiyo/utils/lualine-utils.lua` uses palette colors when available so
  the status line matches.

The feature is opt-in from **Settings → Integrations → Neovim**; when off no
palette file is written and Neovim uses its normal colorscheme.

### Suzuha features intentionally not ported

- **Generated Papirus-based icon theme** — suzuha's GTK integration
  (`integrations/gtk/icons.rs`) generates full `AmaneDynamicLight` /
  `AmaneDynamicDark` icon themes under `~/.local/share/icons/` (Material
  glyphs plus recolorable Papirus folders, inheriting Papirus/Papirus-Dark).
  That requires Papirus and replaces the system icon theme, so it was not
  ported. The existing GTK integration writes generated themes under
  `~/.local/share/themes/` and only updates `icon-theme` through `dconf` when
  a matching `AmaneSidebar{Light,Dark}` theme is already installed under
  `~/.local/share/icons/`.
- **Niri-specific behaviour** — the power menu, overview wallpapers and Niri
  IPC in upstream suzuha were already adapted to Hyprland in this fork; they
  were left as-is rather than re-ported.

### UI audit pass (live + source)

The shell was inspected live with screenshots of the desktop, every settings
page, launcher (apps, command palette, tmux), control centre, utility panel
(notifications, Wi-Fi, Bluetooth, recording), mixer, converter, wallpaper
picker, pomodoro, notification toast and power menu. Fixes applied:

- Removed the duplicate `follow_wallpaper` switch from **Settings → Wallpaper**
  (kept **Follow wallpaper colors** under **Settings → Colors**), so one
  setting no longer appears twice with different labels.
- Clarified **Reduce transparency** in **Settings → Appearance** to note that
  it also makes the bar opaque, not only the wallpaper picker.
- Made the mixer header status read "No apps playing / 1 app playing / N apps
  playing" instead of duplicating "Nothing playing" with the empty state.
- Added a neutral fallback glyph for launcher results whose desktop entry has
  no readable icon (e.g. KDE generic icons missing from the installed theme).
- Kept deliberate upstream/lickintosh behaviour: the empty-desktop active
  app label falls back to the OS name (`NixOS`), and the launcher, power menu
  and notification toast intentionally overlap the screen edges.

## 3. File managers: Strata and Maia

Both are installed through `home/file-managers.nix`, enabled on `terminator` with
`desktop.fileManagers.enable = true`. The module imports Strata's upstream
Home Manager module (`inputs.strata.homeModules.default`) and guards all
configuration behind `pkgs.stdenv.hostPlatform.isLinux`, so the macOS host
(`coffee`) still evaluates `home/default.nix` unchanged.

### Strata (primary)

[lgse/strata](https://github.com/lgse/strata) is a GPU-rendered (Rune)
keyboard-first file manager with Miller-column, icon and list views, fuzzy
search, archive support and rich Quick Look-style previews.

- **Packaging**: `pkgs/strata.nix` packages the official prebuilt release
  `strata-1.5.1-x86_64-unknown-linux-gnu.tar.gz` rather than building the Rust
  workspace (upstream v1.5.1 predates Nix modules; the flake input tracks
  `main` at `bd2e8f3d...` for the module only). The derivation installs the
  binary, plugins, desktop file, icon, portal, FileManager1 D-Bus service,
  licenses, wraps runtime helpers, sets sandbox/GDK-pixbuf environment, and
  exposes `passthru.fileChooserPortal` / `fileManagerService` for the module.
  Its `meta.license` includes the UnRAR redistributable license because the
  bundled release includes UnRAR support.
- **Module settings**:
  - `programs.strata.package = pkgs.strata`
  - `fileChooserPortal.enable = true` — Registers
    `org.freedesktop.impl.portal.FileChooser = strata;*`, so GTK/portal apps'
    Open/Save dialogs use Strata's chooser.
  - `fileManagerService.enable = true` — Registers
    `org.freedesktop.FileManager1`, so "Show in folder" from other apps opens
    Strata.
  - `defaultFileManager = true` — inode/directory (folder) mime handler.
- **Previews**: press `Space` or `F3` for the built-in quick preview; rich
  native previews cover Markdown (including tables), HTML, images/GIF/WebP/
  RAW, PDFs, audio, video, text/code with highlighting, archives and bundled
  Luau preview plugins. `Shift + F3` is the full-window preview action per
  upstream docs. Previews are drawn in-app, so they work without a separate
  Quick Look service.
- **Shortcut**: `SUPER + E` (file manager variable in
  `config/hypr/keybindings.lua`).

### Maia (secondary)

[yappologistic/Maia](https://github.com/yappologistic/Maia) is a fast,
keyboard-first file manager with built-in previews and a command palette.
There is no upstream Nix package or flake, so `pkgs/maia.nix` packages the
`0.8.1` Linux x86_64 release tarball (`autoPatchelfHook` handles the small
runtime libc dependency), installs the `maia` binary, desktop file (with an
absolute `Exec=`), icon and metainfo. It is installed via
`home.packages = [ pkgs.maia ];` but is not the folder MIME handler.

- **Previews**: `Space`, `F3` or `Shift + F3` for preview modes built into
  Maia.
- **Shortcut**: `SUPER + SHIFT + E`.

### Supporting services

- `modules/nixos/desktop/hyprland.nix` enables `services.gvfs.enable = true`,
  which supplies trash, recent files and network/SFTP/SMB mounts for Strata,
  GTK and portal file dialogs. `services.udisks2` is enabled via the desktop stack (`gvfs`/`plasma6`).
- `modules/nixos/nix.nix` adds `https://strata.cachix.org` and its public key
  as extra substituter/key so Strata source builds (if ever needed) can use
  the cache.
- `home/thunar.nix` (dead Thunar module) was deleted so there is no stale file
  manager configuration.

## 4. Nix integration and cleanup

### amane 0.1.3

The flake input `amane` was bumped from 0.1.2 to `0.1.3`
(`03669cbb0c6fbe7960c5d62582742cda0ce82176`) because the mixer needs
`AudioApp` and the `Window` helpers in that release. Consequences:

- `home/amane.nix` installs `inputs.amane.packages.${system}.default`.
- The generated build cache (`~/.cache/amane/project`, `Cargo.toml`,
  `Cargo.lock`, `target/`) is ignored/tool-managed; do not hand-edit it.
- The amane CLI wrapper carries its own cargo/rustc/pkg-config and link paths
  for `amane compile`, so `home/amane.nix` no longer puts `cargo`/`rustc` in
  `home.packages` (it would collide with `lang.rust` if enabled). It keeps a
  `pkg-config`-free runtime tool list: `imagemagick`, `curl`, and optional
  `cava`, `ffmpeg`, `pulseaudio`, `wf-recorder`, `libnotify`, `pipewire`,
  `dconf`.
- `swayosd` stays enabled on `terminator` because the Hyprland keybindings use
  `swayosd-client` for volume/brightness OSD; amane has no equivalent OSD.
  `waybar` and `swaync` stay disabled, and `home/amane.nix` emits warnings if
  amane autostart is enabled while they are on.
- Deprecated `anchor_vertical`/`anchor_horizontal` calls were replaced with
  `align_vertical`/`align_horizontal`; the now-unused `launcher::toggle` was
  removed (IPC handles toggling).

### Keybindings added

`config/hypr/keybindings.lua`:

| Shortcut | Action |
| --- | --- |
| `ALT + SPACE` | Vicinae toggle |
| `SUPER + V` | Vicinae clipboard history |
| `SUPER + E` | Strata |
| `SUPER + SHIFT + E` | Maia |
| `SUPER + SHIFT + L` | amane lock |
| `SUPER + SHIFT + W` | amane wallpaper picker |
| `SUPER + SHIFT + M` | per-app mixer |
| `SUPER + SHIFT + C` | converter |
| `SUPER + SHIFT + R` | start/stop recording |
| `SUPER + SHIFT + P` | amane launcher tmux project mode |

amane IPC targets (`src/main.rs`): `launcher` (`toggle`, `show`, `hide`,
`showTmux`), `utility`, `control`, `settings`, `lock`, `wallpaper`
(`toggle`, `show`, `hide`), `converter`, `mixer`, `record`.

## 5. Verification

Useful commands from the repo root:

```sh
# Evaluate everything (fast, no builds)
nix flake check --no-build path:/home/harsh/dotfiles

# Build the release file manager packages
nix build --no-link --impure --expr 'let f = builtins.getFlake "path:/home/harsh/dotfiles"; o = import /home/harsh/dotfiles/overlays { inputs = f.inputs; }; pkgs = import f.inputs.nixpkgs { system = "x86_64-linux"; overlays = [ o.additions o.modifications ]; config.allowUnfree = true; }; in pkgs.strata'
nix build --no-link --impure --expr 'let f = builtins.getFlake "path:/home/harsh/dotfiles"; o = import /home/harsh/dotfiles/overlays { inputs = f.inputs; }; pkgs = import f.inputs.nixpkgs { system = "x86_64-linux"; overlays = [ o.additions o.modifications ]; config.allowUnfree = true; }; in pkgs.maia'

# Check the Home Manager/NixOS wiring on terminator
nix eval --json --impure --expr 'let f = builtins.getFlake "path:/home/grax/dotfiles"; h = f.homeConfigurations."grax@terminator".config; in { mime = h.xdg.mimeApps.defaultApplications."inode/directory" or null; portal = h.xdg.portal.config.common or {}; portals = map (p: p.name or "?") h.xdg.portal.extraPortals; }'
```

After a rebuild, build and start the shell (the installed `amane` CLI is
0.1.3):

```sh
amane compile
amane restart
```

If the CLI's wrapped environment has a stale `LD_LIBRARY_PATH` from an older
store path during local development, run `amane` with `env -u LD_LIBRARY_PATH`
or open a fresh session.

## 6. Limitations and deliberate differences

- **Quickshell/QML and Hyprland plugin are not used.** lickintosh's capture
  plugin (image of what is behind a window), water-glass physics, title bars,
  desktop icon grid, dock, video wallpapers, AI assistant and macOS global menu
  are not part of amane's widget set. The liquid glass here uses Hyprland's
  layer blur plus an in-shell WGSL shader instead.
- **Spotlight is intentionally omitted** in favour of Vicinae. amane's own
  launcher remains for commands/tmux; it is not bound to the Spotlight slot.
- **Mac-style single menu bar only.** There is no global application menu
  (File/Edit/View…) because amane has no AT-SPI menu bridge; the bar shows the
  active window title/app instead.
- **Previews are per-app.** There is no system-wide Quick Look daemon; Strata
  and Maia each provide in-app previews (Space/F3), and GTK/portal apps use
  Strata's file chooser for open/save dialogs.
- **No generated icon theme.** Papirus/Amandine generation from suzuha is not
  enabled; see above.
- **SwayOSD stays.** amane has no volume/brightness OSD, only the utility
  slider, so `swayosd` remains enabled and bound to the media/function keys.
- **Linux only file managers.** Strata and Maia are gated to Linux; the
  macOS `coffee` host does not install them.
- **Lock screen recovery.** As with suzuha: if amane crashes while the session
  is locked, the compositor keeps the lock (Wayland session-lock semantics).
  With Hyprland 0.57 the crash fallback can be cleared with
  `hyprctl --instance 0 eval 'hl.clear_crashed_lockscreen()'`; otherwise
  recover from another TTY or via `loginctl unlock-session`.
- **Wallpaper folder.** Wallpapers are read from `~/Pictures/Wallpapers` by
  default; change the folder in **Settings → Wallpaper** if yours live
  elsewhere. Weather remains off until a location is set.
