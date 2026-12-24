# WintoLin

Switch from Windows to Linux in two simple steps!

## Traits

### Storage
- `Drive/Media/Phisical`
- `Cloud`

### PackageManager
- `Debian (apt)`
- `Fedora (dnf)`
- `Arch (pacman)`

## Storage Sctructure

```bash
Drive/
├── app_list -> Contains all apps from original machine
├── machine_info.toml -> Contains relevant info about original machine such as OS name or paths
└── polete_home_content -> Contains users directories from home folder
    ├── Documents/(...)
    ├── Downloads/(...)
    ├── Movies/(...)
    └── Pictures/(...)
```