# Changelog

## [0.1.0](https://github.com/terror/vim-profiler/releases/tag/0.1.0) - 2026-12-06

### Added

- Add `--version` flag ([#25](https://github.com/terror/vim-profiler/pull/25) by [terror](https://github.com/terror))

### Changed

- Add context to errors ([#54](https://github.com/terror/vim-profiler/pull/54) by [terror](https://github.com/terror))
- Replace `Command` with `Editor` value enum ([#50](https://github.com/terror/vim-profiler/pull/50) by [terror](https://github.com/terror))
- Require a positive iteration count ([#45](https://github.com/terror/vim-profiler/pull/45) by [terror](https://github.com/terror))
- Fail when (n)vim exits unsuccessfully ([#44](https://github.com/terror/vim-profiler/pull/44) by [terror](https://github.com/terror))
- Discard (n)vim output ([#43](https://github.com/terror/vim-profiler/pull/43) by [terror](https://github.com/terror))
- Write startuptime log to a temporary file ([#36](https://github.com/terror/vim-profiler/pull/36) by [terror](https://github.com/terror))

### Fixed

- Only pass file argument when given ([#42](https://github.com/terror/vim-profiler/pull/42) by [terror](https://github.com/terror))
- Quit with `qa!` ([#41](https://github.com/terror/vim-profiler/pull/41) by [terror](https://github.com/terror))
- Treat `/opt/homebrew` as a system directory ([#40](https://github.com/terror/vim-profiler/pull/40) by [terror](https://github.com/terror))
- Match system plugins on the last line and with CRLF endings ([#39](https://github.com/terror/vim-profiler/pull/39) by [terror](https://github.com/terror))
- Avoid double counting `/usr/local` system plugins ([#38](https://github.com/terror/vim-profiler/pull/38) by [terror](https://github.com/terror))
- Escape plugin directory in regex ([#37](https://github.com/terror/vim-profiler/pull/37) by [terror](https://github.com/terror))

### Misc

- Update README ([#59](https://github.com/terror/vim-profiler/pull/59) by [terror](https://github.com/terror))
- Add `publish` and `readme` recipes ([#58](https://github.com/terror/vim-profiler/pull/58) by [terror](https://github.com/terror))
- Update release workflow ([#57](https://github.com/terror/vim-profiler/pull/57) by [terror](https://github.com/terror))
- Add integration tests ([#56](https://github.com/terror/vim-profiler/pull/56) by [terror](https://github.com/terror))
- Simplify plugin statistics ([#53](https://github.com/terror/vim-profiler/pull/53) by [terror](https://github.com/terror))
- Restructure profiling into `Profiler`, `Profile`, and `Summary` ([#52](https://github.com/terror/vim-profiler/pull/52) by [terror](https://github.com/terror))
- Parse startuptime log without regex ([#51](https://github.com/terror/vim-profiler/pull/51) by [terror](https://github.com/terror))
- Remove comments ([#49](https://github.com/terror/vim-profiler/pull/49) by [terror](https://github.com/terror))
- Configure logger without mutating environment ([#48](https://github.com/terror/vim-profiler/pull/48) by [terror](https://github.com/terror))
- Update to edition 2024 and enforce item ordering ([#47](https://github.com/terror/vim-profiler/pull/47) by [terror](https://github.com/terror))
- Bump env_logger from 0.11.8 to 0.11.12 ([#35](https://github.com/terror/vim-profiler/pull/35) by [app/dependabot](https://github.com/app/dependabot))
- Bump regex from 1.12.2 to 1.13.2 ([#34](https://github.com/terror/vim-profiler/pull/34) by [app/dependabot](https://github.com/app/dependabot))
- Bump log from 0.4.29 to 0.4.35 ([#33](https://github.com/terror/vim-profiler/pull/33) by [app/dependabot](https://github.com/app/dependabot))
- Bump snafu from 0.8.9 to 0.9.2 ([#32](https://github.com/terror/vim-profiler/pull/32) by [app/dependabot](https://github.com/app/dependabot))
- Bump clap from 4.5.54 to 4.5.60 ([#31](https://github.com/terror/vim-profiler/pull/31) by [app/dependabot](https://github.com/app/dependabot))
- Add dependabot configuration ([#30](https://github.com/terror/vim-profiler/pull/30) by [terror](https://github.com/terror))
- Add `bin/package` script ([#29](https://github.com/terror/vim-profiler/pull/29) by [terror](https://github.com/terror))
- Fix CI badge link ([#28](https://github.com/terror/vim-profiler/pull/28) by [terror](https://github.com/terror))
- Use correct repository in changelog binary ([#27](https://github.com/terror/vim-profiler/pull/27) by [terror](https://github.com/terror))
- Download release archives from correct repository ([#26](https://github.com/terror/vim-profiler/pull/26) by [terror](https://github.com/terror))
- Remove broken WSL bash workaround ([#24](https://github.com/terror/vim-profiler/pull/24) by [terror](https://github.com/terror))
- Implement `FromStr` for `Command` ([#23](https://github.com/terror/vim-profiler/pull/23) by [terror](https://github.com/terror))
- Track code coverage metrics ([#22](https://github.com/terror/vim-profiler/pull/22) by [terror](https://github.com/terror))
- Update dependencies ([#21](https://github.com/terror/vim-profiler/pull/21) by [terror](https://github.com/terror))
- Enable release LTO with single codegen unit ([#20](https://github.com/terror/vim-profiler/pull/20) by [terror](https://github.com/terror))
- Add changelog binary ([#19](https://github.com/terror/vim-profiler/pull/19) by [terror](https://github.com/terror))
- Consolidate imports into `main.rs` and `use super::*` in modules ([#18](https://github.com/terror/vim-profiler/pull/18) by [terror](https://github.com/terror))
- Replace `StructOpt` with `Clap` ([#17](https://github.com/terror/vim-profiler/pull/17) by [terror](https://github.com/terror))
- Enforce stricter set of clippy lints ([#16](https://github.com/terror/vim-profiler/pull/16) by [terror](https://github.com/terror))
- Remove `nightly` dependency in justfile ([#15](https://github.com/terror/vim-profiler/pull/15) by [terror](https://github.com/terror))
- Add release workflow ([#14](https://github.com/terror/vim-profiler/pull/14) by [terror](https://github.com/terror))
- Move assets into root ([#13](https://github.com/terror/vim-profiler/pull/13) by [terror](https://github.com/terror))
- Use two-level headings in readme ([#12](https://github.com/terror/vim-profiler/pull/12) by [terror](https://github.com/terror))
- Update dependencies ([#11](https://github.com/terror/vim-profiler/pull/11) by [terror](https://github.com/terror))
- Update dependencies ([#10](https://github.com/terror/vim-profiler/pull/10) by [terror](https://github.com/terror))

## [0.0.4] - 2021-12-20

### Added

- Better error handling
- Minor test restructure
- Usage of pub(crate)

### Fixed

- Windows path regex

## [0.0.3] - 2021-07-28

### Added

- Allow for users to specify a file when executing the program, useful for
  conditionally rendered plugins, as suggested by @AckslD.
- Crates.io badge to readme.

### Fixed

- GitHub actions lint errors

## [0.0.2] - 2021-07-13

### Added

- Added plugin longest and shortest start time to CSV output
- Changed longest, shorted -> max, min in CSV output
- Various cleanup/refactors

### Fixed

- Actually test for plugin maximum and minimum

## [0.0.1] - 2021-07-10

Initial release 🎉
