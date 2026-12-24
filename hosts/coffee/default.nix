# hosts/coffee/default.nix
{
  config,
  pkgs,
  inputs,
  ...
}:
{
  imports = [
    ../../modules
  ];

  ids.gids.nixbld = 350;
  networking = {
    hostName = "coffee";
    computerName = "coffee";
    localHostName = "coffee";
    applicationFirewall = {
      enable = true;
      enableStealthMode = true;
      allowSigned = true;
      allowSignedApp = true;
    };
  };
  system.primaryUser = "grax";

  modules = {
    common.packages.enable = true;
    darwin = {
      # Homebrew stays installed (nix-homebrew); nanobrew manages the packages.
      homebrew.enable = true;
      nanobrew.enable = true;
      settings.enable = true;
      packages.enable = true;
      usb-android-tethering.enable = true;
      fonts.enable = true;
      determinateNix.enable = true;
    };
  };

  environment.systemPackages = with pkgs; [
    darwin.cctools
    llvmPackages.bintools
    secretspec
    # nushell
  ];
  environment.shells = [
    # pkgs.nushell
    pkgs.zsh
  ];

  # system.applications = with pkgs; [
  #   superCmd
  # ];

  users.users.grax = {
    uid = 501;
    description = "grax";
    home = "/Users/grax";
    shell = pkgs.zsh;
  };
}
