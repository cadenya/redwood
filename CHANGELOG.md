# Changelog

Notable changes to Redwood are documented here. This file is maintained by
Release Please from Conventional Commit messages.

## [0.4.0](https://github.com/cadenya/redwood/compare/v0.3.4...v0.4.0) (2027-01-01)


### ⚠ BREAKING CHANGES

* After regenerating a Go SDK, use keyed fields or generated constructors for response unions. Positional literals no longer compile because these structs now keep unknown variants in a private field.

### Features

* pin client requests to dated API editions from OpenAPI ([#24](https://github.com/cadenya/redwood/issues/24)) ([c90405d](https://github.com/cadenya/redwood/commit/c90405dc72ed6397aaa8af3ac9046dd5f30f67f3))


### Bug Fixes

* preserve unknown discriminated union variants in SDK responses ([#23](https://github.com/cadenya/redwood/issues/23)) ([9b3bf86](https://github.com/cadenya/redwood/commit/9b3bf8637b62de09dfd7ca40081c59106fddc818))

## [0.3.4](https://github.com/cadenya/redwood/compare/v0.3.3...v0.3.4) (2026-12-12)


### Bug Fixes

* **go:** sample nested maps with their value type ([#21](https://github.com/cadenya/redwood/issues/21)) ([e2889c6](https://github.com/cadenya/redwood/commit/e2889c6c84c2a68f2f9b1f70ecf1b9f3faac6e89))

## [0.3.3](https://github.com/cadenya/redwood/compare/v0.3.2...v0.3.3) (2026-09-15)


### Bug Fixes

* omit automatic User-Agent in browser TypeScript clients ([#16](https://github.com/cadenya/redwood/issues/16)) ([e72091d](https://github.com/cadenya/redwood/commit/e72091d3d54c82e148b1af159875cec943137d29))

## [0.3.2](https://github.com/cadenya/redwood/compare/v0.3.1...v0.3.2) (2026-09-13)


### Bug Fixes

* **typescript:** expose discriminated union bodies directly ([#14](https://github.com/cadenya/redwood/issues/14)) ([08f184f](https://github.com/cadenya/redwood/commit/08f184f206457ee9eebadcc33c84828c325efcea))

## [0.3.1](https://github.com/cadenya/redwood/compare/v0.3.0...v0.3.1) (2026-09-09)


### Bug Fixes

* **typescript:** flatten nested query params ([#9](https://github.com/cadenya/redwood/issues/9)) ([dd92116](https://github.com/cadenya/redwood/commit/dd92116c2f680f4865db8c5513c91972ef59d21b))


### Refactors

* **cli:** generate typed command conversion ([#6](https://github.com/cadenya/redwood/issues/6)) ([949e243](https://github.com/cadenya/redwood/commit/949e2436d5cce03dd484b94db33bf617980fefdc))


### Build System

* **deps:** bump the github-actions group with 8 updates ([#7](https://github.com/cadenya/redwood/issues/7)) ([23c3de4](https://github.com/cadenya/redwood/commit/23c3de4ee2ea53065ceff2540e6401b563a084d5))

## [0.3.0](https://github.com/cadenya/redwood/compare/v0.2.0...v0.3.0) (2026-08-28)


### Features

* **cli:** flatten request bodies into typed flags ([#4](https://github.com/cadenya/redwood/issues/4)) ([86d7fa6](https://github.com/cadenya/redwood/commit/86d7fa6e8428e288b4914b49ed425a6cc7d88a85))

## [0.2.0](https://github.com/cadenya/redwood/compare/v0.1.0...v0.2.0) (2026-08-27)


### Features

* add curl OpenAPI code samples ([e680671](https://github.com/cadenya/redwood/commit/e680671ec4da6fd8f994ca610066e4b0e3abbaaa))

## 0.1.0

- Initial public release with signed cross-platform archives, Homebrew, and
  Linux packages.
