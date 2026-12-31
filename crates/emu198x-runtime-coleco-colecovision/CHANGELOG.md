# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.47.4](https://github.com/emu198x/coleco-colecovision/compare/emu198x-runtime-coleco-colecovision-v0.47.3...emu198x-runtime-coleco-colecovision-v0.47.4) - 2026-12-31

### Fixed

- play noise at the right speed on the ColecoVision

## [0.47.3](https://github.com/emu198x/coleco-colecovision/compare/emu198x-runtime-coleco-colecovision-v0.47.2...emu198x-runtime-coleco-colecovision-v0.47.3) - 2026-12-30

### Performance

- run the ColecoVision with 67% less processor time

## [0.47.2](https://github.com/emu198x/coleco-colecovision/compare/emu198x-runtime-coleco-colecovision-v0.47.1...emu198x-runtime-coleco-colecovision-v0.47.2) - 2026-12-30

### Dependencies

- updated the following local packages: emu198x-common-coleco-colecovision, emu198x-machine-coleco-colecovision-ntsc, emu198x-machine-coleco-colecovision-pal

## [0.47.1](https://github.com/emu198x/coleco-colecovision/compare/emu198x-runtime-coleco-colecovision-v0.47.0...emu198x-runtime-coleco-colecovision-v0.47.1) - 2026-12-23

### Fixed

- deliver the ColecoVision's frame interrupt as an NMI

## [0.47.0](https://github.com/emu198x/coleco-colecovision/compare/emu198x-runtime-coleco-colecovision-v0.46.3...emu198x-runtime-coleco-colecovision-v0.47.0) - 2026-12-22

### Added

- [**breaking**] recognise ROMs by checksum and move to shell 0.45

### Dependencies

- *(deps)* bump emu198x-zilog-z80 from 0.8.0 to 0.9.0

## [0.46.3](https://github.com/emu198x/coleco-colecovision/compare/emu198x-runtime-coleco-colecovision-v0.46.2...emu198x-runtime-coleco-colecovision-v0.46.3) - 2026-11-03

### Fixed

- Preserve cartridges staged before BIOS loading in version-6 saves, with explicit version-5 readers retaining live media and leaving legacy empty saves empty.

## [0.2.0](https://github.com/emu198x/emu198x/releases/tag/runtime-coleco-colecovision-v0.2.0) - 2026-06-04

### Added

- Z80 group on the shared debug tools (9 machines + Sord M5)
- *(colecovision)* operational parity — runtime crate, MCP server, shell-backed script

### Other

- *(release)* independent per-machine versioning, baseline 0.2.0
- rustfmt the workspace clean
