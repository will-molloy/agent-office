# Changelog

## 0.2.0 (2026-12-22)

<!-- Release notes generated using configuration in .github/release.yml at main -->

## What's Changed
### ✨ Features
* feat: flag agents that need attention by @will-molloy in https://github.com/will-molloy/agent-office/pull/11
* feat: track pull requests, tokens and tickets, and open links by @will-molloy in https://github.com/will-molloy/agent-office/pull/12
### 👷 CI
* ci: list only PRs in the changelog by @will-molloy in https://github.com/will-molloy/agent-office/pull/40


**Full Changelog**: https://github.com/will-molloy/agent-office/compare/v0.1.0...v0.2.0

## 0.1.0 (2026-12-22)


### ✨ Features

* add character sprites drawn from block characters ([06f5600](https://github.com/will-molloy/agent-office/commit/06f560041400d930e208864e2d4b2cfbce620ce2))
* add rooms and transcript events ([dc5aa6e](https://github.com/will-molloy/agent-office/commit/dc5aa6e2109089d3e793e393ab431bb4916b1446))
* add text fitting, shell command splitting and short model names ([f343c52](https://github.com/will-molloy/agent-office/commit/f343c525caccc65a7b9690928747a5f43667768b))
* add the AI-DLC workflow adapter ([8dadcf9](https://github.com/will-molloy/agent-office/commit/8dadcf95322be26be102b382c730294794c718fb))
* add the domain model ([#6](https://github.com/will-molloy/agent-office/issues/6)) ([3525e76](https://github.com/will-molloy/agent-office/commit/3525e767a076e10f089ad4a0b36a31c0667bc450))
* add the UI theme, rows and state ([247f433](https://github.com/will-molloy/agent-office/commit/247f433d40c9fb1a16075bc4b7ccb8be8c0292a3))
* classify tool calls into rooms and summarize them ([3b45ac0](https://github.com/will-molloy/agent-office/commit/3b45ac0bdba952e40e45a2c83955f957a27cca4a))
* compose the frame and the details pane ([25e06a1](https://github.com/will-molloy/agent-office/commit/25e06a1341a1cb74551bfa1f425b28d4d782709c))
* derive presence from an agent at a given time ([5626529](https://github.com/will-molloy/agent-office/commit/5626529e56e0b7d4e0fad6e32972c73cc6948bd0))
* discover and tail transcript files ([3bceda7](https://github.com/will-molloy/agent-office/commit/3bceda71d00d6a34c8224219e1eb58b748f3acf0))
* draw a room's agents as sprite cards ([e7d423a](https://github.com/will-molloy/agent-office/commit/e7d423a2c023bba08f0149ad0a4bf9f9cb289576))
* draw agents as character sprites in the room boxes ([#9](https://github.com/will-molloy/agent-office/issues/9)) ([4277c52](https://github.com/will-molloy/agent-office/commit/4277c52551275deb18c09a2a4f62deceb5b2fca9))
* draw the table and the text room boxes ([18466e5](https://github.com/will-molloy/agent-office/commit/18466e53354af7ad9a4b07ff954c1ea8cec13095))
* fold transcript lines into agent state ([99f59e3](https://github.com/will-molloy/agent-office/commit/99f59e3fd01c03e2641f5688e55fa99e1e8d0dee))
* parse transcript lines ([24f36c9](https://github.com/will-molloy/agent-office/commit/24f36c9f5f3e4502a42e526609f9c388acea7595))
* run the TUI on the watch thread ([c55ea60](https://github.com/will-molloy/agent-office/commit/c55ea60d380b11faf889ced2aa750cca78a11bb9))
* show agents in text rooms and a table view ([#8](https://github.com/will-molloy/agent-office/issues/8)) ([af333de](https://github.com/will-molloy/agent-office/commit/af333de728bdb31234b323cc873ed9265bffae7c))
* watch agent transcripts ([#7](https://github.com/will-molloy/agent-office/issues/7)) ([35ce731](https://github.com/will-molloy/agent-office/commit/35ce731f466b4cbc82a2d205ccc00677a5a6a489))
* watch transcripts on a thread ([2f4c690](https://github.com/will-molloy/agent-office/commit/2f4c690e31f3047bafc77d2be0975d23e4e7f9d7))


### 📝 Documentation

* add build and coverage badges and fix the install URL ([b51ecf9](https://github.com/will-molloy/agent-office/commit/b51ecf9cd27c672b1eb45774df433295a5cf291e))
* add the readme, contributing guide and agent instructions ([a87a012](https://github.com/will-molloy/agent-office/commit/a87a0128739ba3a60d98df4c92d6a60267c8b205))
* describe the domain model in ARCHITECTURE.md ([3d9f390](https://github.com/will-molloy/agent-office/commit/3d9f390f7c4b966e91f02e134a24035f776ab917))
* describe the file event watcher ([84a4182](https://github.com/will-molloy/agent-office/commit/84a4182d9494b3529b6bb7b6adbb96bb911ef50e))
* describe the text office in the README, ARCHITECTURE and CONTRIBUTING ([79a894e](https://github.com/will-molloy/agent-office/commit/79a894eef2a36fae3d86795ac9abd3ae2d68b9ce))
* show the sprites in the README and ARCHITECTURE ([e025528](https://github.com/will-molloy/agent-office/commit/e025528df31c4bd10b2a46a24e75810bcf8e9d01))


### ⚡ Performance

* read transcripts on file events instead of polling ([#10](https://github.com/will-molloy/agent-office/issues/10)) ([5a4038c](https://github.com/will-molloy/agent-office/commit/5a4038c18790108ed7ae16eb43aa4e5b1fe42bd4))


### ✅ Tests

* add an ignored benchmark for scanning transcripts ([f74eedb](https://github.com/will-molloy/agent-office/commit/f74eedb4d0f98f5a4af15654aa853f6fe5bc00a0))


### 📦 Build

* add notify ([30ff03f](https://github.com/will-molloy/agent-office/commit/30ff03fdbc968f6140ca7d913e634924cdfecdd1))
* add ratatui and the chrono clock feature ([c400112](https://github.com/will-molloy/agent-office/commit/c4001124de06f5d5792c914de6f97199557d03be))
* add the Cargo manifest and a clap stub binary ([b4fe86f](https://github.com/will-molloy/agent-office/commit/b4fe86f532f5d3086bb1756bdb89c878649631e9))


### 👷 CI

* build on Windows and macOS ([2c55939](https://github.com/will-molloy/agent-office/commit/2c55939d022707c20f28b907884d19d8dacd6aad))
* build only main and the bottom PR of a stack ([#36](https://github.com/will-molloy/agent-office/issues/36)) ([23f01ad](https://github.com/will-molloy/agent-office/commit/23f01ad9a0606158282fef3e9337f5d1f4ce920b))
* build, lint and test on Linux, with Codecov coverage ([91c24d3](https://github.com/will-molloy/agent-office/commit/91c24d3baae1acf9bc35c3069129c5fc106556c1))
* check commit messages and PR titles with commitlint ([6ce395a](https://github.com/will-molloy/agent-office/commit/6ce395a0661f05039dc983c04300db6045f4f0e7))
* release with release-please ([0ce3932](https://github.com/will-molloy/agent-office/commit/0ce39323ab6a1d074a4e0b1295798da4fa8b50c6))
* stop building on macOS ([#38](https://github.com/will-molloy/agent-office/issues/38)) ([dfe0c30](https://github.com/will-molloy/agent-office/commit/dfe0c3082d1159b23970ca26c8941b91739a2c13))


### 🔧 Miscellaneous

* add editor, git and lint config with the GPL-2.0 license ([a87fa3e](https://github.com/will-molloy/agent-office/commit/a87fa3e9162d3add7d71cde4ec679b38147fe37a))
* add the Renovate config ([c03c8bc](https://github.com/will-molloy/agent-office/commit/c03c8bc08cdd17e3a5ddd4e0158dc239095dc04c))
* set up the repository and CI with a clap stub ([#5](https://github.com/will-molloy/agent-office/issues/5)) ([2738a59](https://github.com/will-molloy/agent-office/commit/2738a59ebb20f29c37f6c8ff634d9a8a99e4620d))
