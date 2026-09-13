# Passwords

## Types
| Password | Purpose | Default |
|----------|---------|---------|
| Login    | user account (numbers/letters/mixed) | set during install |
| Format   | wipe everything via GRUB entry | `1234` |
| Sudo     | admin elevation (same as login, or separate) | same as login |
| Encryption | LUKS2 disk unlock (optional) | set during install |

## Validation rules
- **Numbers only**: 4+ digits
- **Letters only**: 4+ chars
- **Mixed**: letters + digits, 4+ chars

## CLI
```bash
werlist99-password format --set 9876     # set Format password
werlist99-password format --show         # show current (owner only)
werlist99-password sudo --set on|off     # tie sudo to login password
```

## GUI
Settings → Accounts → Change Password (login, format, sudo).