# Format Mode

Wipes all personal data and restores the first-install snapshot,
without reinstalling.

## How to use
1. Reboot and press **Shift** during boot → GRUB menu
2. Select **"Format & Reset Werlist99"**
3. Enter format password (default `1234`)
4. Confirm with `<password>a` (e.g. `1234a`)
5. System wipes /home, recreates user `werlist99`, cleans packages, reboots

## What is deleted
- All files in `/home`
- All installed apps
- All settings
- All personal data

## What stays
- Base system
- First-install snapshot (restored)

## Change the password
```bash
werlist99-password format --set 9876
# GUI: Settings → Format Mode → Change Format Password
```
Stored (mode 600) in `/etc/werlist99/format.pass`.

## Safety
Password + confirmation (pass + `a`) + clear warnings.
The GRUB entry uses `systemd.unit=werlist99-format.service`.