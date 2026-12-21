# Changelog

## Unreleased

### Added

- Add CONTRIBUTING.md (2026-12-02, `9293574`)
- Add SECURITY.md (2026-12-02, `fa06aa6`)
- Add docs directory (2026-12-02, `6d10b3e`)
- Add CHANGELOG.md (2026-12-02, `c00e664`)
- Add CI workflow and normalize formatting (2026-11-30, `861fd22`)
- Add missing component files (2026-11-30, `cecdb3a`)
- add mkinitcpio-conf component for initramfs configuration (2026-11-30, `4c662b8`)

### Fixed

- enforce #![forbid(unsafe_code)] with SPDX and add AAA integration tests (2026-12-19, `e092e2b`)
- Fix missing FromStr trait import in tests (2026-11-30, `d431ea9`)

### Changed

- Load and persist mkinitcpio config across CLI invocations (2026-12-02, `c135e79`)
- Write state atomically with owner-only permissions (2026-12-02, `04d63e5`)
- Remove build artifacts from tracking and ignore target/ (2026-11-30, `d1f156e`)
