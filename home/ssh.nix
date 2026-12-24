{
  myLib,
  config,
  pkgs,
  lib,
  ...
}:
myLib.mkHomeModule {
  globalConfig = config;
  name = "ssh";
  description = "OpenSSH client configuration with multiplexing and macOS Keychain";
  enableDefault = true;
  config = {
    programs.ssh = {
      enable = true;
      enableDefaultConfig = false;
      settings = {
        "*" = {
          ForwardAgent = false;
          AddKeysToAgent = "yes";
          Compression = false;
          ServerAliveInterval = 60;
          ServerAliveCountMax = 3;
          HashKnownHosts = false;
          UserKnownHostsFile = "~/.ssh/known_hosts";
          ControlMaster = "auto";
          ControlPath = "~/.ssh/cm-%r@%h:%p";
          ControlPersist = "10m";
        }
        // lib.optionalAttrs pkgs.stdenv.hostPlatform.isDarwin {
          # macOS gets its allowed signers from the SOPS secret module.
          UseKeychain = "yes";
        };
        "github.com" = {
          HostName = "github.com";
          User = "git";
          IdentityFile = "~/.ssh/github";
          IdentitiesOnly = true;
        };
      };
    };

    # Allowed signers for verifying SSH-signed commits locally. macOS gets
    # this file from the SOPS secret module instead.
    home.file.".ssh/allowed_signers" = lib.mkIf (!pkgs.stdenv.hostPlatform.isDarwin) {
      text = "jogi123678@gmail.com ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIDZ/OtFV1UKFM2V2hkzOFmvPfZOYsHHlFtYLi42yNWBv jogi123678@gmail.com\n";
    };
  };
}
