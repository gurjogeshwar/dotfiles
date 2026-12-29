# amane shell

This directory is the amane desktop shell configuration for the `terminator` host:
Rust source, WGSL shaders, the cava visualiser config and runtime settings.
Home Manager symlinks `~/.config/amane` here and symlinks
`~/.local/state/amane/settings` to the checked-in `settings` file, so the
shell and its settings window write directly back into this checkout.

The shell needs **amane 0.1.3 or newer**. The flake lockfile pins the amane
input to the 0.1.3 revision because the per-app mixer uses the newer
`AudioApp` API and `open_window` helpers.

## Enabling it

In `hosts/terminator/home.nix`:

```nix
desktop = {
  amane = {
    enable = true;
    autostart = true; # adds AMANE_AUTOSTART=1 for config/hypr/autostart.lua
  };
  waybar.enable = false;
  swaync.enable = false;
};
```

`home/amane.nix` installs the amane CLI (which carries its own Rust toolchain
and link paths for `amane compile`), plus runtime helpers (`imagemagick`,
`curl`, and optional `cava`, `ffmpeg`, `pulseaudio`, `wf-recorder`,
`libnotify`, `pipewire`, `dconf`). It also emits warnings if autostart is on
while waybar or swaync is still enabled. `swayosd` is deliberately kept for
the volume/brightness OSD because amane has no equivalent OSD.

After a Nix rebuild, in a session:

```sh
amane compile   # first build takes a few minutes
amane run
```

For development, `amane dev` rebuilds and restarts on saves. Only one shell
instance runs at a time.

## What is in this configuration

### macOS-style top bar

- Liquid-glass bar (`bar_transparent=true` by default): the bar layer uses
  namespace `amane-bar`, which Hyprland blurs via the `amane-bar-blur` layer
  rule in `config/hypr/windows.lua`. `shaders/glass.wgsl` draws the frosted
  theme tint, slow liquid bands, moving sheen, rim glow and subtle grain on
  top of that blur. `src/glass.rs` feeds it theme-aware values. Disable with
  **Settings → Status bar → Liquid glass bar** (or `bar_transparent=false`) for the
  classic opaque rounded bar. `reduce_transparency=true` also falls back to
  opaque.
- Dynamic notch in the centre (media, pomodoro timer and recording states),
  or a classic centre layout when `bar_notch=false`.
- Left: power/menu logo, focused Hyprland app name (via IPC socket2), compact
  workspaces and optional workspace names.
- Right: volume, battery, optional memory ring, Wi-Fi/network signal,
  Bluetooth quick toggle, Control Center button, clock with notification
  badge, and optional recording pill.
- The **Spotlight search icon was removed** from the bar (`bar_spotlight` is
  gone from settings, defaults and the bar settings page). Search/launching
  is handled by **Vicinae** (`ALT + SPACE`); amane's own `launcher` remains
  available for the tmux project picker and command palette.

### Suzuha-derived shell features

The source began as a fork of [suzuha](https://github.com/MystiaFin/suzuha)
and has been ported from Niri to Hyprland. In addition to the existing bar,
wallpaper, lock screen, overlays, converter, pomodoro, recorder, floating
widgets and settings window, these suzuha features were added back:

- **Per-app volume mixer** (`src/mixer.rs`, `src/mixer/`): open with
  `amane ipc call mixer`, the launcher command, or `SUPER + SHIFT + M`.
- **USB device notifications** (`src/devices.rs`, enabled by default from
  `main.rs`): `udevadm` add/remove events become `notify-send` notifications.
- **Wallpaper picker and shuffle** (`src/wallpaper/`): picker IPC, folder
  listing, persisted selection in `~/.local/state/amane/wallpaper-selection`,
  circular/fade transitions, and interval-based random shuffle. Default
  folder is `~/Pictures/Wallpapers`; configure in **Settings → Wallpaper**
  or open with `SUPER + SHIFT + W`. Local wallpapers added from
  `trofimovby/macOS-Wallpapers`: `macos-sonoma-dark.jpg`,
  `macos-sequoia-dark.jpg` and `macos-tahoe-beach-dusk.png` (selected).
- **logind-driven lock screen** (`src/lock_screen/`): listens to logind so
  `loginctl lock-session`, lid close or hypridle lock brings it up. PAM uses
  the standard `login` service; `SUPER + SHIFT + L` calls
  `amane ipc call lock`. After a `nixos-rebuild switch`, run
  `amane compile && amane restart` before locking: a shell started before the
  switch keeps the old glibc and cannot load the new PAM modules, rejecting
  every password until restarted.
- **Neovim integration** (`src/integrations/neovim.rs`, off by default):
  writes `~/.local/state/amane/nvim-palette.lua` with a Catppuccin-shaped
  palette derived from the shell theme. The dotfiles Neovim config reads it
  in `config/nvim/lua/kiyo/utils/amane.lua` and applies it in
  `lua/kiyo/plugins/colorscheme.lua` and `lua/kiyo/utils/lualine-utils.lua`;
  it also watches for palette updates.
- `src/app_icon.rs`, `src/theme/oklch.rs`, and the launcher's **Mixer**
  command.

### Lock screen and wallpaper ownership

amane owns the wallpaper layer and the session lock screen:

- `hyprpaper` is no longer installed or started from `config/hypr/autostart.lua`.
- `hyprlock` is no longer installed; `config/hypr/hyprlock.conf` was removed.
- `config/hypr/hypridle.conf` still handles idle timing, but its `lock_cmd`
  is `amane ipc call lock` and `loginctl lock-session` also reaches amane
  through logind.
- `config/swaync/config.json`'s lock button (used if swaync is ever brought
  back) calls `amane ipc call lock`.
- `modules/nixos/security.nix` no longer defines a `hyprlock` PAM service;
  amane uses PAM's `login` service.
- The dead `home/thunar.nix` module was removed.

## Keybindings

Vicinae is the primary launcher; amane's bar/overlays are clickable. Extra
bindings added in `config/hypr/keybindings.lua`:

| Shortcut | Action |
| --- | --- |
| `ALT + SPACE` | Toggle Vicinae |
| `SUPER + E` | Strata file manager |
| `SUPER + SHIFT + E` | Maia file manager |
| `SUPER + SHIFT + L` | Lock with amane |
| `SUPER + SHIFT + W` | Wallpaper picker |
| `SUPER + SHIFT + M` | Per-app mixer |
| `SUPER + SHIFT + C` | Converter |
| `SUPER + SHIFT + R` | Start/stop recording |
| `SUPER + SHIFT + P` | amane launcher in tmux project mode |

IPC targets (see `src/main.rs`): `launcher` (`toggle`, `show`, `hide`,
`showTmux`), `utility`, `control`, `settings`, `lock`, `wallpaper`
(`toggle`, `show`, `hide`), `converter`, `mixer`, `record`.

## File managers and macOS-like previews

`home/file-managers.nix` (opt-in via `desktop.fileManagers.enable = true`;
enabled on `terminator`) configures Linux-only file managers without affecting the
Darwin host:

- **Strata 1.5.1** is the default folder handler (`inode/directory`), answers
  `org.freedesktop.FileManager1` ("Show in folder"), and provides the
  `org.freedesktop.impl.portal.FileChooser` portal with fallback backends.
  Its upstream Home Manager module comes from the `strata` flake input; the
  package is the official prebuilt release wrapped in `pkgs/strata.nix` so
  profile switches do not rebuild the Rust workspace. Preview with `Space`
  or `F3` (press `Shift + F3`/full-window action per upstream docs); rich
  native previews cover Markdown, HTML, images/GIF/WebP/RAW, PDF, audio,
  video, archives and bundled Luau plugins.
- **Maia 0.8.1** is installed as a secondary keyboard-first file manager via
  `pkgs/maia.nix` (no upstream Nix package). Preview with `Space`, `F3` or
  `Shift + F3`; it also has built-in preview editing and a command palette.
- `modules/nixos/desktop/hyprland.nix` enables `services.gvfs` for trash,
  recent files and network/SFTP/SMB mounts used by Strata and GTK/portal
  apps. `udisks2` is enabled via the desktop stack (`gvfs`/`plasma6`).

## Keeping the look

`settings` is symlinked to `~/.local/state/amane/settings`, and the shell
rewrites it in place, so edits in the settings window land in this file. Diff
it after changes.

It pins `scheme=catppuccin` and `follow_wallpaper=false` so the palette stays
static Catppuccin Mocha (Blue accent, Lavender hover, adjusted in
`src/theme/scheme.rs`) instead of being derived from the wallpaper. It also
sets `bar_height=34`, `bar_transparent=true`, `workspace_style=numbers`, and
turns on the lickintosh-style notch/status area. Weather is off until a
location is set under **Settings → Weather**.

## Theme integrations

All integrations are off by default and opt-in under
**Settings → Integrations**:

| Setting | Writes / does |
| --- | --- |
| `integration_gtk` | `~/.local/share/themes/AmaneDynamic{Light,Dark}/`, `dconf` gtk-theme/icon-theme/color-scheme, symlinks `~/.config/gtk-4.0/gtk.css`, restarts `xdg-desktop-portal-gnome` (it only sets the icon theme if a matching theme is installed) |
| `integration_terminal` | kitty/foot palette files, reloads kitty and signals foot processes |
| `integration_tmux` | `~/.local/state/amane/tmux-colors.conf` and reloads tmux |
| `integration_neovim` | `~/.local/state/amane/nvim-palette.lua`; consumed by this repo's Neovim config |
| `integration_vesktop` | managed block in Vesktop `quickCss.css` |
| `integration_spotify` | `~/.cache/amane/theme/spotify.css` |
| `integration_btop` | `~/.config/btop/themes/amane.theme` |
| `integration_cava` | `~/.config/cava/themes/amane` |

Newer suzuha also generates full `AmaneDynamicLight` / `AmaneDynamicDark`
icon themes under `~/.local/share/icons/` (Material glyphs plus recolored
Papirus folders). That is not ported here because it depends on Papirus and
replaces the system icon theme; this config's GTK integration only updates
`icon-theme` through dconf when a matching `AmaneSidebar{Light,Dark}` theme
already exists.

## Fonts

Four families are required (installed by `modules/nixos/fonts.nix`):

- Poppins (the text-width heuristic in `src/bar/pill.rs` is calibrated to it)
- JetBrainsMono Nerd Font
- Symbols Nerd Font
- Material Design Icons

## Limitations / differences from lickintosh

- lickintosh's Quickshell/QML shell and Hyprland capture/titlebar plugin are
  not used directly; amane is a Rust Wayland layer-shell shell. Features were
  reimplemented with amane's APIs and Hyprland layer rules.
- No license/dock/desktop-icon grid, AI assistant, video wallpapers, or
  hyprland-plugin water physics; these are outside amane's current widget set.
- Spotlight is intentionally omitted in favour of Vicinae.
- amane has no system tray/StatusNotifier implementation; its tray setting
  is the notification/Wi-Fi/Bluetooth glyph set in the bar.
- Waybar/swaync remain disabled on `terminator`; swayosd remains enabled for the
  keyboard-triggered volume/brightness OSD.

## Upstream references

The reference clones `lickintosh/` and `suzuha/` remain untracked in the
dotfiles root for comparison. To see local changes against suzuha:

```sh
diff -ru ../../suzuha/src src
```

For the full design/porting notes, including Nix wiring and cleanup, see
[`docs/amane-desktop-rice.md`](../../docs/amane-desktop-rice.md).
