# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.47.4](https://github.com/emu198x/coleco-colecovision/compare/emu198x-common-coleco-colecovision-v0.47.3...emu198x-common-coleco-colecovision-v0.47.4) - 2026-12-31

### Fixed

- play noise at the right speed on the ColecoVision

## [0.47.3](https://github.com/emu198x/coleco-colecovision/compare/emu198x-common-coleco-colecovision-v0.47.2...emu198x-common-coleco-colecovision-v0.47.3) - 2026-12-30

### Performance

- run the ColecoVision with 67% less processor time

## [0.47.2](https://github.com/emu198x/coleco-colecovision/compare/emu198x-common-coleco-colecovision-v0.47.1...emu198x-common-coleco-colecovision-v0.47.2) - 2026-12-30

### Performance

- run the ColecoVision with about 30% less processor time

## [0.47.1](https://github.com/emu198x/coleco-colecovision/compare/emu198x-common-coleco-colecovision-v0.47.0...emu198x-common-coleco-colecovision-v0.47.1) - 2026-12-23

### Fixed

- deliver the ColecoVision's frame interrupt as an NMI

## [0.47.0](https://github.com/emu198x/coleco-colecovision/compare/emu198x-common-coleco-colecovision-v0.46.2...emu198x-common-coleco-colecovision-v0.47.0) - 2026-12-22

### Added

- [**breaking**] recognise ROMs by checksum and move to shell 0.45

### Dependencies

- *(deps)* bump emu198x-zilog-z80 from 0.8.0 to 0.9.0

## [0.2.0](https://github.com/emu198x/emu198x/releases/tag/machine-coleco-colecovision-v0.2.0) - 2026-06-04

### Added

- Z80 group on the shared debug tools (9 machines + Sord M5)
- *(colecovision)* operational parity — runtime crate, MCP server, shell-backed script
- *(borders)* TMS9918 — canonical TV-visible frame with border
- *(emu198x-colecovision)* headless runner + BIOS boot smoke
- *(machine-coleco-colecovision)* fresh-write machine wiring against pin-driven bus

### Fixed

- *(z80)* reliable single-instruction stepping via a retirement counter

### Other

- *(release)* independent per-machine versioning, baseline 0.2.0
- *(z80)* collapse per-machine stepping into a shared Z80Stepper trait
