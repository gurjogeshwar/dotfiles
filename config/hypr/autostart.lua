hl.on("hyprland.start", function()
  hl.exec_cmd("dbus-update-activation-environment --systemd --all")
  hl.exec_cmd("systemctl --user start hyprpolkitagent")
  hl.exec_cmd("hypridle")
  hl.exec_cmd("systemctl --user start vicinae.service")
  -- waybar is started by waybar.service (programs.waybar.systemd.enable); don't launch a second copy here.
  hl.exec_cmd("hyprctl setcursor MacOS-Tahoe-Cursor 24")
  hl.exec_cmd(
    "wl-clip-persist --clipboard regular --all-mime-type-regex '^(?!x-kde-passwordManagerHint).+'"
  )
  -- amane owns the wallpaper layer, so hyprpaper is not started here.
  hl.exec_cmd("nextcloud --background")
  -- Start Hex voice dictation silently in the background for Right Ctrl dictation.
  hl.exec_cmd("hex start")

  -- amane shell, opt-in. home/amane.nix exports AMANE_AUTOSTART=1 when
  -- desktop.amane.autostart is enabled, and symlinks this shell's source to
  -- dotfiles/config/amane. Left off by default because amane draws its own
  -- bar and notification daemon, which would sit on top of waybar and swaync.
  -- `amane run` only starts the last `amane compile`, so compile automatically
  -- on first boot when the cached binary does not exist yet. Lock immediately
  -- once amane's IPC socket is up so auto-login shows the amane lock screen.
  if os.getenv("AMANE_AUTOSTART") == "1" then
    hl.exec_cmd(
      [[sh -c 'bin="${XDG_CACHE_HOME:-$HOME/.cache}/amane/amane-shell"; if [ ! -x "$bin" ]; then amane compile; fi || exit 1; (i=0; while [ "$i" -lt 75 ]; do [ "$(amane ipc call lock 2>/dev/null)" = "ok" ] && exit 0; sleep 0.2; i=$((i + 1)); done) & exec amane run']]
    )
  end
end)
