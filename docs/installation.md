# Installation

This document contains platform-specific installation instructions for using these dotfiles.
We keep platform-specific commands separated to avoid confusion.

> **Note:** these instructions assume you have `git` and basic system tools installed.

---

## 1. Prerequisites

### Install Nix

We recommend the **Determinate Nix Installer** for a modern, flake-ready experience:

```bash
# macOS & Linux
curl -fsSL https://install.determinate.systems/nix | sh -s -- install
```

### Setup SOPS (Age Key)

**CRITICAL**: You MUST have your age private key in place **before** your first build, or `sops-nix` will fail to decrypt secrets.

1.  Follow **[Secrets Guide](secrets.md)** to generate your key.
2.  Ensure it is at `~/.config/sops/age/keys.txt`.

---

## 2. Quick Clone

```bash
git clone https://github.com/gurjogeshwar/dotfiles.git ~/dotfiles
cd ~/dotfiles
```

---

## 3. Bootstrap & Build

### macOS (Darwin)

If this is your first time setting up `nix-darwin`, bootstrap using the experimental `nix run`:

```bash
# Bootstrap using the 'coffee' macOS host configuration
sudo nix run nix-darwin/master#darwin-rebuild -- switch --flake .#coffee
```

### Linux (NixOS)

```bash
# Build and switch to the 'terminator' host configuration as root
sudo nixos-rebuild switch --flake "path:$HOME/dotfiles#terminator"
```

> **Note:** this repository uses Git's SHA-256 object format. Some Nix/libgit2
> versions fail on `--flake .#terminator` with `unknown object format 'sha256'`;
> the `path:` flake reference avoids Git parsing. Adjust the path if your clone
> is not at `~/dotfiles`.

#### Fresh install on bare metal with disko (`terminator`)

> **Warning:** this erases both NVMe disks. The layout in
> `hosts/terminator/disko.nix` expects:
>
> - `/dev/nvme0n1` (512 GB) → 8 GB `/boot` (EFI), 16 GB swap, remainder btrfs
>   with `/` and `/nix` subvolumes
> - `/dev/nvme1n1` (1 TB) → btrfs mounted at `/home`
>
> Verify the device names with `lsblk` and update `hosts/terminator/disko.nix`
> if they differ. All NixOS and Home Manager packages live in `/nix/store` on
> the 512 GB disk; only user files live on the 1 TB disk.

1. **Create the NixOS minimal installer USB** (macOS commands shown; on Linux
   write the ISO directly to the USB device with `dd`):

   ```bash
   cd ~/Downloads
   curl -LO https://channels.nixos.org/nixos-26.11/latest-nixos-minimal-x86_64-linux.iso
   curl -LO https://channels.nixos.org/nixos-26.11/latest-nixos-minimal-x86_64-linux.iso.sha256
   shasum -a 256 -c latest-nixos-minimal-x86_64-linux.iso.sha256

   diskutil list
   diskutil unmountDisk /dev/diskN
   sudo dd if=latest-nixos-minimal-x86_64-linux.iso of=/dev/rdiskN bs=4m
   sync
   diskutil eject /dev/diskN
   ```

   Boot the target from the USB in UEFI mode. Disable Secure Boot if needed.

2. **Connect networking** on the target console. Ethernet works automatically;
   for Wi-Fi use:

   ```bash
   nmtui
   # or:
   nmcli device wifi list --rescan yes
   nmcli device wifi connect "<SSID>" password "<PASSWORD>"
   ip -brief address
   ```

   Optional SSH access from another machine:

   ```bash
   # On the target console
   passwd        # set a password for the live nixos user
   ip -brief address

   # On your machine
   ssh nixos@<target-ip>
   ```

3. **Clone the repository on the target** (it is cloned again as `grax` after
   installation):

   ```bash
   git clone https://github.com/gurjogeshwar/dotfiles.git ~/dotfiles
   cd ~/dotfiles
   ```

4. **Verify the disks** match `hosts/terminator/disko.nix`:

   ```bash
   lsblk -o NAME,SIZE,TYPE,MODEL,SERIAL,FSTYPE,MOUNTPOINTS
   grep -n 'device = ' hosts/terminator/disko.nix
   ```

   Expected:

   ```nix
   device = "/dev/nvme0n1"; # 512 GB system disk (boot, swap, root, /nix)
   device = "/dev/nvme1n1"; # 1 TB home disk (/home)
   ```

5. **Partition, format, and mount with disko** (erases both disks):

   ```bash
   sudo swapoff -a 2>/dev/null || true

   sudo nix --experimental-features "nix-command flakes" run \
     github:nix-community/disko/latest -- \
     --mode destroy,format,mount \
     --yes-wipe-all-disks \
     --flake "path:$HOME/dotfiles#terminator"
   ```

   Verify the layout before installing:

   ```bash
   mount | grep /mnt
   lsblk -o NAME,SIZE,FSTYPE,MOUNTPOINTS
   swapon --show
   ```

   Expected: `/mnt`, `/mnt/boot`, `/mnt/nix` on the 512 GB disk, `/mnt/home`
   on the 1 TB disk, and 16 GB swap active.

6. **Install NixOS**:

   ```bash
   sudo nixos-install --flake "path:$HOME/dotfiles#terminator" --no-root-password
   ```

   Then reboot and remove the USB installer:

   ```bash
   sudo reboot
   ```

7. **First boot**: log in as `grax` (initial password `7890` from the host
   config), change the password, and clone the dotfiles into the expected home
   path so the out-of-store symlinks resolve:

   ```bash
   passwd
   git clone https://github.com/gurjogeshwar/dotfiles.git ~/dotfiles
   cd ~/dotfiles
   ```

   Verify the installation:

   ```bash
   hostname        # terminator
   findmnt / /boot /nix /home
   swapon --show
   ```

#### Remote install with disko + nixos-anywhere

To install from another machine over SSH instead of running `nixos-install` on
the target:

> **Warning:** this also erases both NVMe disks. Confirm device names in
> `hosts/terminator/disko.nix` first.

1. Boot the target from the NixOS minimal installer USB and connect networking.
2. On the target console, set a password for the live `nixos` user and note
   the IP:

   ```bash
   passwd
   ip -brief address
   ```

3. From your machine, `git add -A` so the flake sees any new files, then run
   `nixos-anywhere`. It uses the disko layout from the flake to partition,
   format, install, and reboot:

   ```bash
   git add -A
   nix run github:nix-community/nixos-anywhere -- \
     --flake .#terminator \
     --target-host nixos@<target-ip> \
     --build-on remote
   ```

---

## 4. Modern Management with `nh` (Recommended)

This configuration includes **`nh` (Nix Helper)** for a better CLI experience.

### System Updates

Instead of `nixos-rebuild` or `darwin-rebuild`, use:

```bash
nh os switch -H <hostname> "path:$HOME/dotfiles"
```

`programs.nh.flake` in `home/cli/nh.nix` currently points to `~/dotfiles`
without the `path:` prefix. Pass `"path:$HOME/dotfiles"` explicitly instead of
`.` so Nix does not fail on the SHA-256 Git repository with
`unknown object format 'sha256'`.

### Home Manager Updates

Instead of `home-manager switch`, use:

```bash
nh home switch -c <username>@<hostname> "path:$HOME/dotfiles"
```

---

## 5. Standard Tools (Fallback)

If you don't use `nh` or prefer the standard commands:

### Home Manager (Standalone)

```bash
home-manager switch --flake .#grax@coffee
```

### Manual Flake Build

```bash
nix build .#darwinConfigurations.coffee.system
./result/sw/bin/darwin-rebuild switch --flake .#coffee
```

---

## Post-install

1.  **Git Configuration**: Ensure your user details are set in `config/git/config`.
2.  **Shell**: If you switched to Zsh/Nushell, you might need to add them to `/etc/shells` if Nix didn't do it automatically.
3.  **Secrets**: Re-run the switch command after adding your SSH/Signing keys to your personal `secrets.yaml`.
4.  **Storage Layout (`terminator`)**: `findmnt / /boot /nix /home` should show `/`, `/boot`, and `/nix` on the 512 GB disk (`nvme0n1`) and `/home` on the 1 TB disk (`nvme1n1`). Nix packages live in `/nix/store` on the 512 GB disk.
5.  **amane Top Bar (`terminator`)**: On first boot, Hyprland's autostart automatically runs `amane compile` (which takes a few minutes) if `~/.cache/amane/amane-shell` does not exist yet, then starts `amane run`. On subsequent logins it runs `amane run` directly. To rebuild manually after editing `config/amane`, run:

    ```bash
    amane compile --restart
    ```

---

## Troubleshooting

- **Missing Keys**: If you get a "SOPS error" during build, check `~/.config/sops/age/keys.txt`.
- **Experimental Features**: If `nix` commands fail, ensure `nix-command` and `flakes` are in `nix.conf`.
- **Dirty Tree**: If the flake doesn't pick up new files, remember to `git add` them first.
- **SHA-256 Git Repository**: If `nixos-install`, `disko`, or `nixos-rebuild` fails with `opening Git repository ...: unknown object format 'sha256'`, the cloned repo uses Git's SHA-256 object format and the installed `libgit2` cannot read it. Use a `path:` flake reference instead of `.#terminator`:

  ```bash
  # During install from the live installer
  sudo nixos-install --flake "path:$HOME/dotfiles#terminator" --no-root-password

  # On the installed system
  sudo nixos-rebuild switch --flake "path:$HOME/dotfiles#terminator"
  ```

  If `/mnt` was unmounted after a reboot, remount the disko layout with:

  ```bash
  sudo nix run github:nix-community/disko/latest -- \
    --mode mount \
    --flake "path:$HOME/dotfiles#terminator"
  ```
