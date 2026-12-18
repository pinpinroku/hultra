# CHANGELOG

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [6.0.0] - 2026-10-20

### Changed

- **Breaking:** `install` expects the file URL instead of the page URL.
  ```bash
  # before
  hultra install https://gamebanana.com/mods/718100

  # after
  hultra install https://gamebanana.com/mods/download/718100#FileInfo_1824962
  ```

### Added

- Add `everest` subcommand to install/update `Everest`.
- Add shell completions for bash, fish and zsh.

## [5.0.0] - 2026-03-23

### Changed

- **Breaking:** `--directory` expects the game installation root directory instead of the `Mods` subdirectory.

## [4.0.0] - 2026-02-13

### Added

- Add `-m, --use-api-mirror` option to support using a mirror during initial database fetching.
- Add `--log-file PATH` option to write `DEBUG` logs to a specified file.
- Cache file hashes to `~/.local/state/hultra/checksum.cache`.

### Changed

- **Breaking:** Change the repository name from `everest-mod-cli` to `hultra`.
- **Breaking:** Change the project license from `MIT` to `GPLv3`.
- **Breaking:** Change the short form of `--mirror-priority` from `-m` to `-p`.
- **Breaking:** Update all mods by default in `update`, removing the need for `--install`.
- **Breaking:** Make `-d, --directory` global, so it works before or after subcommands.
- **Breaking:** Disable log output by default; use `RUST_LOG` or `--log-file PATH` to view detailed logs.
- Allow `install` to accept multiple URLs at once instead of one by one.
- Speed up file lookup in ZIP archives and reduce memory usage.
- Skip hash calculation when not needed.
- Reuse cached hashes to speed up `update`.

### Fixed

- Support `everest.yml` alongside `everest.yaml` when parsing mod metadata, fixing missed detection, skipped updates, and duplicate downloads.

### Removed

- **Breaking:** Remove `-v, --verbose` flag.
