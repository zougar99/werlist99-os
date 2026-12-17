#!/usr/bin/env bash
# shellcheck disable=SC2034
# Werlist99 OS - archiso profile definition (Arch Linux base)
# https://github.com/zougar99/werlist99-os

iso_name="werlist99"
iso_label="WERLIST99_$(date +%Y%m)"
iso_publisher="Werlist99 Project <https://github.com/zougar99/werlist99-os>"
iso_application="Werlist99 OS"
iso_version="$(date +%Y.%m.%d)"
install_dir="werlist99"
buildmodes=('iso')
bootmodes=('bios.syslinux.mbr' 'bios.syslinux.eltorito' 'uefi-ia32.grub.esp' 'uefi-x64.grub.esp' 'uefi-ia32.grub.eltorito' 'uefi-x64.grub.eltorito')
arch="x86_64"
pacman_conf="pacman.conf"
airootfs_image_type="squashfs"
airootfs_image_tool_options=('-comp' 'xz' '-Xbcj' 'x86' '-b' '1M' '-Xdict-size' '1M')
bootstrap_tarball_compression=('zstd' '-c' '-T0' '--auto-threads=logical' '--long' '-19')
file_permissions=(
  ["/etc/shadow"]="0:0:400"
  ["/etc/greetd"]="0:0:755"
  ["/root"]="0:0:750"
  ["/etc/werlist99"]="0:0:755"
  ["/etc/werlist99/format.pass"]="0:0:600"
  ["/usr/local/bin"]="0:0:755"
)
