# SigmaOS-mkinitcpio-conf

SigmaOS mkinitcpio-conf component - mkinitcpio configuration management.

## Features

- Hook management (add, remove, list)
- Preset management (add, render)
- Compression support (gzip, bzip2, xz, lzma, lzop, zstd, none)
- Default hooks (base, udev, autodetect, modconf, block, filesystems, keyboard, keymap, consolefont)
- JSON persistence at `$XDG_STATE_HOME/sigmaos/mkinitcpio-conf.json`

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## CLI Usage

```sh
sigmaos-mkinitcpio-conf hook-add <name> <stage>
sigmaos-mkinitcpio-conf hook-remove <name>
sigmaos-mkinitcpio-conf preset-add <name> [hooks...]
sigmaos-mkinitcpio-conf preset-render <name>
sigmaos-mkinitcpio-conf list
sigmaos-mkinitcpio-conf save
sigmaos-mkinitcpio-conf load
sigmaos-mkinitcpio-conf render-hooks
```

## License

GPL-3.0-or-later

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector & registry
- [SigmaOS-meta](https://github.com/AaryanSinghChauhan09/SigmaOS-meta) — fleet status & agent guide
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers
