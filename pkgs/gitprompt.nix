{ pkgs, rustPlatform, ... }:

let
  inherit (pkgs) lib;

  # Only the workspace manifest, lockfile and this member's sources are needed.
  # Keeping `target/` out of the store matters here — gitprompt is on every
  # prompt draw, so a bloated binary is felt.
  src = lib.fileset.toSource {
    root = ./..;
    fileset = lib.fileset.unions [
      ../Cargo.toml
      ../Cargo.lock
      ../crates/gitprompt/Cargo.toml
      ../crates/gitprompt/src
    ];
  };

in
rustPlatform.buildRustPackage {
  pname = "gitprompt";
  version = "0.1.0";

  inherit src;

  buildAndTestSubdir = "crates/gitprompt";

  cargoLock = {
    lockFile = ./../Cargo.lock;
  };

  # The tests shell out to a real `git` and build real repositories, so the
  # sandbox needs git available at build time. Without it they skip silently
  # and the escape-sequence pinning in `render` is all that gets checked.
  nativeBuildInputs = [ pkgs.git ];

  # `render` pins the exact bytes of the prompt segment against what the shell
  # used to emit, and `dirty` verifies the indicator's meaning. Both are cheap
  # and both are the whole contract with config/zsh, so run them every build.
  doCheck = true;

  meta = {
    description = "Fast git branch and dirty indicator for shell prompts";
    homepage = "https://github.com/gurjogeshwar/dotfiles";
    license = lib.licenses.mit;
    mainProgram = "gitprompt";
    platforms = lib.platforms.unix;
  };
}
