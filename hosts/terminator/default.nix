{
  config,
  pkgs,
  inputs,
  ...
}:
{
  imports = [
    # Include the results of the hardware scan.
    ./hardware-configuration.nix
    ../../modules
    inputs.disko.nixosModules.disko
    ./disko.nix
    inputs.hex.nixosModules.hex
    inputs.asus-fan-control.nixosModules.default
  ];

  # Bootloader.
  boot.loader.systemd-boot.enable = true;
  boot.loader.efi.canTouchEfiVariables = true;

  # Ryzen 7 5800H / FA506QM: prevent the HPET clocksource watchdog from falsely
  # marking TSC unstable at boot and falling back to slow HPET syscalls.
  boot.kernelParams = [
    "tsc=nowatchdog"
    "clocksource=tsc"
  ];

  networking.hostName = "terminator";

  # Enable networking
  networking.networkmanager.enable = true;

  # Hardware & power services used by amane (battery, bluetooth, power profiles)
  services.upower.enable = true;
  services.power-profiles-daemon.enable = true;
  hardware.bluetooth.enable = true;

  # Enable OpenSSH (from the reference hades host config)
  services.openssh = {
    enable = true;
    settings = {
      PermitRootLogin = "yes";
      PasswordAuthentication = true; # Set to false after setting up SSH keys
      X11Forwarding = false;
    };
    openFirewall = true;
  };

  # Enable the X11 windowing system (used by SDDM).
  services.xserver.enable = true;

  # Hyprland-only session (default set by modules.nixos.desktop.hyprland).
  services.displayManager.sddm.enable = true;

  # Configure keymap in X11
  services.xserver.xkb = {
    layout = "us";
    variant = "";
  };

  # Set your time zone.
  time.timeZone = "Asia/Kolkata";

  # Select internationalisation properties.
  i18n.defaultLocale = "en_IN";

  i18n.extraLocaleSettings = {
    LC_ADDRESS = "en_IN";
    LC_IDENTIFICATION = "en_IN";
    LC_MEASUREMENT = "en_IN";
    LC_MONETARY = "en_IN";
    LC_NAME = "en_IN";
    LC_NUMERIC = "en_IN";
    LC_PAPER = "en_IN";
    LC_TELEPHONE = "en_IN";
    LC_TIME = "en_IN";
  };

  # Enable CUPS to print documents.
  services.printing.enable = true;

  # Enable sound with pipewire.
  services.pulseaudio.enable = false;
  security.rtkit.enable = true;
  services.pipewire = {
    enable = true;
    alsa.enable = true;
    alsa.support32Bit = true;
    pulse.enable = true;
    # If you want to use JACK applications, uncomment this
    # jack.enable = true;
  };

  # Define a user account. Don't forget to set a password with ‘passwd’.
  users = {
    defaultUserShell = pkgs.zsh;
    users.grax = {
      isNormalUser = true;
      description = "grax";
      # Keep user services (Rex, etc.) running after logout, as in hades.
      linger = true;
      # Password is "7890" (SHA-512 crypt hash). Change with `passwd` or replace this hash.
      hashedPassword = "$6$uS3oT5ARrHxAdwb1$pYBhVhiXXhwaSvPuBpftHTv//W/wxNzTANr5CYWsy3EFLQI8ysxUbuLzsbYDOp5O8DgWx159DkW3KueAfFNln0";
      extraGroups = [
        "networkmanager"
        "wheel"
        "docker"
        "adbusers"
      ];
    };
  };

  # Allow the wheel group (grax) to use sudo without a password -> full root access.
  security.sudo.wheelNeedsPassword = false;

  programs.zsh.enable = true;

  # Keep the laptop running at all times: ignore lid close and idle sleep on
  # both AC power and battery.
  services.logind.settings.Login = {
    HandleLidSwitch = "ignore";
    HandleLidSwitchExternalPower = "ignore";
    HandleLidSwitchDocked = "ignore";
    IdleAction = "ignore";
  };

  # Auto-login to Hyprland so amane immediately takes over with its lock screen.
  # Logging out still returns to SDDM (relogin defaults to false).
  services.displayManager.autoLogin = {
    enable = true;
    user = "grax";
  };

  # Install firefox.
  programs.firefox.enable = true;

  # Local voice dictation (github:anomalyco/hex)
  programs.hex.enable = true;

  # ASUS laptop fan control CLI, menu bar API, and GPUI GUI
  programs.asus-fan-control = {
    enable = true;
    allowGroupAccess = true;
  };

  # Allow unfree packages
  nixpkgs.config.allowUnfree = true;

  # List packages installed in system profile.
  environment.systemPackages = with pkgs; [
    neovim
    vim
    wget
    curl
    git
    zed-editor
    opencode
    antigravity-cli
    antigravity-ide
    ghostty
    google-chrome
  ];

  system.stateVersion = "26.11";

  modules = {
    common.packages.enable = true;
    nixos = {
      android.enable = true;
      docker.enable = true;
      fonts.enable = true;
      gaming.enable = true;
      nvidia.enable = true;
      nix.enable = true;
      nixld.enable = true;
      desktop.hyprland.enable = true;
      security.enable = true;
    };
  };
}
