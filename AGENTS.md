# AGENTS.md — SigmaOS-mkinitcpio-conf

Machine-readable rules for AI agents working in this repository.

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## Rules

- Single `main` branch; feature branches only for work needing tests,
  merged after tests pass.
- No `unsafe` code (crate has `#![forbid(unsafe_code)]`).
- No hardcoded secrets — env vars or secret manager only.
- GPL-3.0-or-later. SigmaOS identity only; no upstream project references.
- Docs live in the GitHub Wiki; keep `docs/` minimal staging content.
- Follow SOLID, DRY, KISS, YAGNI; fail-fast errors; secure defaults.
- Component manifest: `COMPONENT.toml`. Interconnect: `tools-sigmaos.sh`.

## Current Working & Connection Status

**Status**: Stable and operational
**Purpose**: mkinitcpio configuration management for initramfs generation
**Interconnects with**:
- SigmaOS-sigma-kernel (kernel module selection)
- SigmaOS-sigma-bootloader (bootloader integration)
- SigmaOS-arch-chroot (chroot initramfs setup)
- SigmaOS-pacstrap (system installation initramfs)

## AI Agent Rules for Future Development

1. **Architecture**: Maintain hook system with stage-based execution (early/preinstall/install/postinstall/cleanup)
2. **Testing**: Add integration tests with actual initramfs generation
3. **Performance**: Optimize for complex hook configurations (50+ hooks)
4. **Security**: Validate hook paths to prevent arbitrary code execution
5. **Interconnectivity**: Integrate with SigmaOS-sigma-kernel for module auto-detection

## Inspiration from Open Source Components

Architecture inspired by:
- Arch Linux mkinitcpio (initramfs generation)
- Debian initramfs-tools (hook system)
- Dracut (modular initramfs framework)

## Repository Skill

- Read `.agents/skills/sigmaos-mkinitcpio-conf-maintenance/SKILL.md` before changing code, tests, manifests, or documentation.
- Also load `~/.agents/skills/sigmaos-universal-component-maintenance/SKILL.md` (universal rules for all SigmaOS repos).
- Also load `~/.agents/skills/sigmaos-engineering-principles-extended/SKILL.md` (domain-specific rules).
- Also load `.agents/skills/sigmaos-debian-mint-parity/SKILL.md`, `.agents/skills/sigmaos-testing-and-verification/SKILL.md`, and `.agents/skills/sigmaos-docs-wiki-and-security/SKILL.md`.
