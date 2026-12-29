# Disk layout managed by disko (https://github.com/nix-community/disko).
#
# Verify which NVMe device is which on the target before the first install:
#   lsblk -dnbo NAME,SIZE,MODEL
#   ls -l /dev/disk/by-id/ | grep nvme
#
# /dev/nvme0n1 (512 GB) -> 8G /boot (EFI), 16G swap, rest btrfs (/ and /nix)
# /dev/nvme1n1 (1 TB)   -> btrfs mounted at /home
{
  disko.devices = {
    disk = {
      system = {
        type = "disk";
        # 512 GB NVMe disk (root, /nix, /boot and swap).
        device = "/dev/nvme0n1";
        content = {
          type = "gpt";
          partitions = {
            boot = {
              size = "8G";
              type = "EF00";
              content = {
                type = "filesystem";
                format = "vfat";
                mountpoint = "/boot";
                mountOptions = [ "umask=0077" ];
              };
            };
            swap = {
              size = "16G";
              content = {
                type = "swap";
                resumeDevice = false;
              };
            };
            root = {
              size = "100%";
              content = {
                type = "btrfs";
                extraArgs = [ "-f" ];
                subvolumes = {
                  "/root" = {
                    mountpoint = "/";
                    mountOptions = [
                      "compress=zstd"
                      "noatime"
                    ];
                  };
                  # Keep the Nix store (all system and Home Manager packages)
                  # on the 512 GB disk.
                  "/nix" = {
                    mountpoint = "/nix";
                    mountOptions = [
                      "compress=zstd"
                      "noatime"
                    ];
                  };
                };
              };
            };
          };
        };
      };

      home = {
        type = "disk";
        # 1 TB NVMe disk (/home).
        device = "/dev/nvme1n1";
        content = {
          type = "gpt";
          partitions = {
            home = {
              size = "100%";
              content = {
                type = "filesystem";
                format = "btrfs";
                extraArgs = [ "-f" ];
                mountpoint = "/home";
                mountOptions = [
                  "compress=zstd"
                  "noatime"
                ];
              };
            };
          };
        };
      };
    };
  };
}
