# Changelog

## [2.20.0](https://github.com/jdx/hk/compare/v2.19.0..v2.20.0) - 2027-01-01

### 🚀 Features

- **(builtins)** add no_fixup_commits to catch leftover fixup commits by [@jdx](https://github.com/jdx) in [#2178](https://github.com/jdx/hk/pull/2178)
- **(check)** share hook and step progress with clx 4 hosts by [@jdx](https://github.com/jdx) in [#2184](https://github.com/jdx/hk/pull/2184)
- **(step)** share cached check results between git worktrees by [@jdx](https://github.com/jdx) in [#2157](https://github.com/jdx/hk/pull/2157)

### 🐛 Bug Fixes

- **(builtins)** pass ox_lint when oxlint ignores every file by [@jdx](https://github.com/jdx) in [#2155](https://github.com/jdx/hk/pull/2155)
- **(builtins)** check .tofu and .tofutest.hcl files with tofu by [@jdx](https://github.com/jdx) in [#2177](https://github.com/jdx/hk/pull/2177)
- **(pkl)** load presets that re-export Config.Step, and evaluate configs with pklr 9 by [@jdx](https://github.com/jdx) in [#2174](https://github.com/jdx/hk/pull/2174)
- **(stash)** stop duplicating lines both a step and unstaged changes added by [@jdx](https://github.com/jdx) in [#2168](https://github.com/jdx/hk/pull/2168)
- **(step)** check files that start with a private key in text steps by [@jdx](https://github.com/jdx) in [#2150](https://github.com/jdx/hk/pull/2150)
- **(step)** check files when one is named like an option, such as --help by [@jdx](https://github.com/jdx) in [#2152](https://github.com/jdx/hk/pull/2152)
- **(step)** apply stage patterns when a commit only deletes files by [@jdx](https://github.com/jdx) in [#2167](https://github.com/jdx/hk/pull/2167)

### 🚜 Refactor

- migrate from eyre to jdx-err by [@jdx](https://github.com/jdx) in [#2163](https://github.com/jdx/hk/pull/2163)

### 📚 Documentation

- refresh competitor benchmark for v2.19.0 by [@jdx](https://github.com/jdx) in [#2166](https://github.com/jdx/hk/pull/2166)

### 🛡️ Security

- **(agents)** make .claude/skills a link to .agents/skills by [@jdx](https://github.com/jdx) in [#2181](https://github.com/jdx/hk/pull/2181)
- say that hk does not accept external pull requests by [@jdx](https://github.com/jdx) in [#2179](https://github.com/jdx/hk/pull/2179)
- send failure mails without a stored key by [@jdx](https://github.com/jdx) in [#2182](https://github.com/jdx/hk/pull/2182)

### 🔍 Other Changes

- **(release)** install only the tools each release job uses by [@jdx](https://github.com/jdx) in [#2145](https://github.com/jdx/hk/pull/2145)
- **(release)** sign in to Claude without a stored API key by [@jdx](https://github.com/jdx) in [#2180](https://github.com/jdx/hk/pull/2180)
- **(release)** update Rust to stable before building hk by [@jdx](https://github.com/jdx) in [#2189](https://github.com/jdx/hk/pull/2189)
- cancel a pull request's perf measurement once it is merged or closed by [@jdx](https://github.com/jdx) in [#2148](https://github.com/jdx/hk/pull/2148)
- compare instruction counts measured in the same environment by [@jdx](https://github.com/jdx) in [#2147](https://github.com/jdx/hk/pull/2147)
- update facteur to v0.1.0 by [@jdx](https://github.com/jdx) in [#2183](https://github.com/jdx/hk/pull/2183)
- remove Entire's Brain from the agent setup by [@jdx](https://github.com/jdx) in [#2188](https://github.com/jdx/hk/pull/2188)

### 📦️ Dependency Updates

- update rust crate usage-rs to v7.8.0 by [@renovate[bot]](https://github.com/renovate[bot]) in [#2153](https://github.com/jdx/hk/pull/2153)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#2160](https://github.com/jdx/hk/pull/2160)
- update github actions by [@renovate[bot]](https://github.com/renovate[bot]) in [#2158](https://github.com/jdx/hk/pull/2158)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#2161](https://github.com/jdx/hk/pull/2161)
- update mise tools by [@renovate[bot]](https://github.com/renovate[bot]) in [#2159](https://github.com/jdx/hk/pull/2159)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#2162](https://github.com/jdx/hk/pull/2162)
- update rust crate xx to v3 by [@renovate[bot]](https://github.com/renovate[bot]) in [#2170](https://github.com/jdx/hk/pull/2170)
- update xx to v3 by [@jdx](https://github.com/jdx) in [#2169](https://github.com/jdx/hk/pull/2169)
- update usage to v8 by [@jdx](https://github.com/jdx) in [#2172](https://github.com/jdx/hk/pull/2172)
- update rust crate demand to v2.4.5 by [@renovate[bot]](https://github.com/renovate[bot]) in [#2185](https://github.com/jdx/hk/pull/2185)

## [2.19.0](https://github.com/jdx/hk/compare/v2.18.0..v2.19.0) - 2026-12-25

### 🚀 Features

- **(builtins)** check header length and body blank line in check_conventional_commit by [@jdx](https://github.com/jdx) in [#2102](https://github.com/jdx/hk/pull/2102)
- **(builtins)** add bun_lint linter by [@jdx](https://github.com/jdx) in [#2110](https://github.com/jdx/hk/pull/2110)
- **(builtins)** add check_vcs_permalinks to catch GitHub links to a moving line by [@jdx](https://github.com/jdx) in [#2144](https://github.com/jdx/hk/pull/2144)
- **(check)** show findings inline in GitHub Actions without a flag by [@jdx](https://github.com/jdx) in [#2141](https://github.com/jdx/hk/pull/2141)
- **(run)** run commit-msg for each commit in a --from-ref range by [@jdx](https://github.com/jdx) in [#2105](https://github.com/jdx/hk/pull/2105)
- **(step)** add skip_generated to leave linguist-generated files alone by [@jdx](https://github.com/jdx) in [#2132](https://github.com/jdx/hk/pull/2132)

### 🐛 Bug Fixes

- **(config)** re-evaluate hk.pkl when files loaded with read() change by [@jdx](https://github.com/jdx) in [#2118](https://github.com/jdx/hk/pull/2118)
- **(install)** keep existing hooks when Git refuses to write its config by [@jdx](https://github.com/jdx) in [#2133](https://github.com/jdx/hk/pull/2133)
- **(install)** keep one hook per event when switching hook types fails by [@jdx](https://github.com/jdx) in [#2135](https://github.com/jdx/hk/pull/2135)
- **(run)** don't abort when git pushes over SSH and output is large by [@jdx](https://github.com/jdx) in [#2124](https://github.com/jdx/hk/pull/2124)
- **(stash)** warn when unstaged config changes affect a stashing run by [@jdx](https://github.com/jdx) in [#2111](https://github.com/jdx/hk/pull/2111)
- **(stash)** commit and push hundreds of files on Windows with stash = "git" by [@jdx](https://github.com/jdx) in [#2128](https://github.com/jdx/hk/pull/2128)
- **(step)** use each workspace's mise tools under HK_MISE by [@jdx](https://github.com/jdx) in [#2117](https://github.com/jdx/hk/pull/2117)
- **(step)** reuse cached results when a step's env blanks the ref range by [@jdx](https://github.com/jdx) in [#2131](https://github.com/jdx/hk/pull/2131)

### 📚 Documentation

- **(pkl)** show how to fix hk.pkl files that pklr 8 rejects by [@jdx](https://github.com/jdx) in [#2138](https://github.com/jdx/hk/pull/2138)
- refresh competitor benchmark for v2.18.0 by [@jdx](https://github.com/jdx) in [#2123](https://github.com/jdx/hk/pull/2123)
- tell agents to end fix replies with a 👍 request by [@jdx](https://github.com/jdx) in [#2140](https://github.com/jdx/hk/pull/2140)

### 🛡️ Security

- shard the macOS libgit2 bats run across two runners by [@jdx](https://github.com/jdx) in [#2103](https://github.com/jdx/hk/pull/2103)
- ask for a 👍 instead of a comment on other people's reports by [@jdx](https://github.com/jdx) in [#2126](https://github.com/jdx/hk/pull/2126)
- shard the nolibgit2 bats tests on hosted macOS by [@jdx](https://github.com/jdx) in [#2137](https://github.com/jdx/hk/pull/2137)

### 🔍 Other Changes

- set minimum_release_age = "0s" for arbitre by [@jdx](https://github.com/jdx) in [#2098](https://github.com/jdx/hk/pull/2098)
- ask for a 👍 instead of a write-up in fix comments by [@jdx](https://github.com/jdx) in [#2125](https://github.com/jdx/hk/pull/2125)
- restore the release label when updating a release PR by [@jdx](https://github.com/jdx) in [#2142](https://github.com/jdx/hk/pull/2142)

### 📦️ Dependency Updates

- bump mbx to 2.4.0 by [@jdx](https://github.com/jdx) in [#2100](https://github.com/jdx/hk/pull/2100)
- update jdx crates by [@renovate[bot]](https://github.com/renovate[bot]) in [#2112](https://github.com/jdx/hk/pull/2112)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#2116](https://github.com/jdx/hk/pull/2116)
- update github actions by [@renovate[bot]](https://github.com/renovate[bot]) in [#2114](https://github.com/jdx/hk/pull/2114)
- update mise tools by [@renovate[bot]](https://github.com/renovate[bot]) in [#2113](https://github.com/jdx/hk/pull/2113)
- update rust crates by [@renovate[bot]](https://github.com/renovate[bot]) in [#2115](https://github.com/jdx/hk/pull/2115)
- update rust crate pklr to v7.1.0 by [@renovate[bot]](https://github.com/renovate[bot]) in [#2119](https://github.com/jdx/hk/pull/2119)
- update git2 to 0.22 for RUSTSEC-2026-0706 by [@jdx](https://github.com/jdx) in [#2120](https://github.com/jdx/hk/pull/2120)
- update rust crate expr-lang to v2.1.1 by [@renovate[bot]](https://github.com/renovate[bot]) in [#2136](https://github.com/jdx/hk/pull/2136)
- update rust crate pklr to v8 by [@renovate[bot]](https://github.com/renovate[bot]) in [#2139](https://github.com/jdx/hk/pull/2139)
- update rust crate demand to v2.4.4 by [@renovate[bot]](https://github.com/renovate[bot]) in [#2143](https://github.com/jdx/hk/pull/2143)

## [2.18.0](https://github.com/jdx/hk/compare/v2.17.0..v2.18.0) - 2026-12-18

### 🚀 Features

- **(builtins)** support betterleaks 2 in the betterleaks builtin by [@jdx](https://github.com/jdx) in [#2089](https://github.com/jdx/hk/pull/2089)
- **(builtins)** add arbitre builtin for the renamed jactionlint by [@jdx](https://github.com/jdx) in [#2095](https://github.com/jdx/hk/pull/2095)
- **(check)** add a findings baseline so checks fail only on new findings by [@jdx](https://github.com/jdx) in [#2070](https://github.com/jdx/hk/pull/2070)
- **(config)** follow a git branch with @~branch in hk:/git modules by [@jdx](https://github.com/jdx) in [#2094](https://github.com/jdx/hk/pull/2094)
- **(step)** enforce read-only command effects with an experimental OS sandbox (--sandbox) by [@jdx](https://github.com/jdx) in [#2072](https://github.com/jdx/hk/pull/2072)

### 🐛 Bug Fixes

- **(builtins)** stop kingfisher commits scan passing without scanning by [@jdx](https://github.com/jdx) in [#2083](https://github.com/jdx/hk/pull/2083)
- **(builtins)** stop gitleaks commits scan passing without scanning by [@jdx](https://github.com/jdx) in [#2084](https://github.com/jdx/hk/pull/2084)
- **(builtins)** find Windows shims in format-diff and sarif-diff by [@jdx](https://github.com/jdx) in [#2086](https://github.com/jdx/hk/pull/2086)
- **(check-case-conflict)** detect conflicts with committed non-ASCII file names by [@jdx](https://github.com/jdx) in [#2090](https://github.com/jdx/hk/pull/2090)

### 📚 Documentation

- refresh competitor benchmark for v2.17.0 by [@jdx](https://github.com/jdx) in [#2082](https://github.com/jdx/hk/pull/2082)

### 🛡️ Security

- check daily for a week-old release to follow by [@jdx](https://github.com/jdx) in [#2091](https://github.com/jdx/hk/pull/2091)

### 🔍 Other Changes

- lint this repo's workflows with arbitre instead of jactionlint by [@jdx](https://github.com/jdx) in [#2096](https://github.com/jdx/hk/pull/2096)

### 📦️ Dependency Updates

- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#2075](https://github.com/jdx/hk/pull/2075)
- update rust crate pklr to v7.0.1 by [@renovate[bot]](https://github.com/renovate[bot]) in [#2078](https://github.com/jdx/hk/pull/2078)
- bump mbx to 2.2.0 by [@jdx](https://github.com/jdx) in [#2087](https://github.com/jdx/hk/pull/2087)
- update rust crate clx to v3.0.7 by [@renovate[bot]](https://github.com/renovate[bot]) in [#2092](https://github.com/jdx/hk/pull/2092)
- update rust crate usage-rs to v7.6.1 by [@renovate[bot]](https://github.com/renovate[bot]) in [#2097](https://github.com/jdx/hk/pull/2097)

## [2.17.0](https://github.com/jdx/hk/compare/v2.16.0..v2.17.0) - 2026-12-15

### 🚀 Features

- **(builtins)** add check_portable_filenames to flag non-portable filenames by [@jdx](https://github.com/jdx) in [#2041](https://github.com/jdx/hk/pull/2041)
- **(builtins)** add uv_lock and uv_export builtins by [@jdx](https://github.com/jdx) in [#2042](https://github.com/jdx/hk/pull/2042)
- **(lsp)** add an experimental language server for editor diagnostics and formatting by [@jdx](https://github.com/jdx) in [#2071](https://github.com/jdx/hk/pull/2071)

### 🐛 Bug Fixes

- **(agent)** stop a step's grandchild that calls setsid as the stop-hook deadline fires by [@jdx](https://github.com/jdx) in [#2065](https://github.com/jdx/hk/pull/2065)
- **(builtins)** fail ryl steps on problems ryl cannot fix by [@jdx](https://github.com/jdx) in [#2052](https://github.com/jdx/hk/pull/2052)
- **(init)** generate hk.pkl with top-level steps as the docs show by [@jdx](https://github.com/jdx) in [#2047](https://github.com/jdx/hk/pull/2047)
- **(stash)** honor hk.stashUntracked from git config by [@jdx](https://github.com/jdx) in [#2048](https://github.com/jdx/hk/pull/2048)
- **(stash)** honor git config hk.stash in hooks by [@jdx](https://github.com/jdx) in [#2055](https://github.com/jdx/hk/pull/2055)
- **(step)** apply check_diff patches for several files without a final newline by [@jdx](https://github.com/jdx) in [#2044](https://github.com/jdx/hk/pull/2044)
- **(step)** run check-only steps after the fixers of their files in fix runs by [@jdx](https://github.com/jdx) in [#2077](https://github.com/jdx/hk/pull/2077)

### 📚 Documentation

- refresh competitor benchmark for v2.16.0 by [@jdx](https://github.com/jdx) in [#2036](https://github.com/jdx/hk/pull/2036)
- refresh competitor benchmark for v2.16.0 by [@jdx](https://github.com/jdx) in [#2057](https://github.com/jdx/hk/pull/2057)

### ⚡ Performance

- **(step)** apply check_diff patches without pausing other steps by [@jdx](https://github.com/jdx) in [#2043](https://github.com/jdx/hk/pull/2043)

### 🧪 Testing

- **(builtins)** exempt fastq 1.20.4 from aube's trust check in npm tool stubs by [@jdx](https://github.com/jdx) in [#2067](https://github.com/jdx/hk/pull/2067)

### 🛡️ Security

- **(builtins)** format YAML batches in one yq run with yq 4.54.3 by [@jdx](https://github.com/jdx) in [#2045](https://github.com/jdx/hk/pull/2045)
- **(config)** amend and import Pkl modules from a git repository at a pinned ref by [@jdx](https://github.com/jdx) in [#2069](https://github.com/jdx/hk/pull/2069)
- **(deps)** update mise tools by [@renovate[bot]](https://github.com/renovate[bot]) in [#2059](https://github.com/jdx/hk/pull/2059)
- **(deps)** update mise tools by [@renovate[bot]](https://github.com/renovate[bot]) in [#2062](https://github.com/jdx/hk/pull/2062)
- **(deps)** relock benchmark tools to match mise.toml by [@jdx](https://github.com/jdx) in [#2068](https://github.com/jdx/hk/pull/2068)

### 🔍 Other Changes

- **(benchmark)** lead refresh pull requests with what changed by [@jdx](https://github.com/jdx) in [#2040](https://github.com/jdx/hk/pull/2040)
- **(benchmark)** run prek and lefthook fixers that share no file at the same time by [@jdx](https://github.com/jdx) in [#2049](https://github.com/jdx/hk/pull/2049)
- **(ci)** update mbx action to v1.10.0 so empty cache volumes restore from the GitHub cache by [@jdx](https://github.com/jdx) in [#2046](https://github.com/jdx/hk/pull/2046)
- run bats jobs with rush instead of GNU parallel by [@jdx](https://github.com/jdx) in [#2054](https://github.com/jdx/hk/pull/2054)

### 📦️ Dependency Updates

- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#2031](https://github.com/jdx/hk/pull/2031)
- update jdx/packslip action to v1.11.6 by [@renovate[bot]](https://github.com/renovate[bot]) in [#2033](https://github.com/jdx/hk/pull/2033)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#2035](https://github.com/jdx/hk/pull/2035)
- update dependency communique to latest by [@renovate[bot]](https://github.com/renovate[bot]) in [#2034](https://github.com/jdx/hk/pull/2034)
- update rust crate usage-rs to v7.6.0 by [@renovate[bot]](https://github.com/renovate[bot]) in [#2037](https://github.com/jdx/hk/pull/2037)
- update rust crate xx to v2.7.1 by [@renovate[bot]](https://github.com/renovate[bot]) in [#2056](https://github.com/jdx/hk/pull/2056)
- update jdx/workflows action to v1.3.2 by [@renovate[bot]](https://github.com/renovate[bot]) in [#2058](https://github.com/jdx/hk/pull/2058)
- update rust crate serde-saphyr to v3 by [@renovate[bot]](https://github.com/renovate[bot]) in [#2060](https://github.com/jdx/hk/pull/2060)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#2061](https://github.com/jdx/hk/pull/2061)
- bump mbx to 2.1.0 by [@jdx](https://github.com/jdx) in [#2063](https://github.com/jdx/hk/pull/2063)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#2064](https://github.com/jdx/hk/pull/2064)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#2066](https://github.com/jdx/hk/pull/2066)
- update dependency lefthook to v2.3.2 by [@renovate[bot]](https://github.com/renovate[bot]) in [#2074](https://github.com/jdx/hk/pull/2074)

## [2.16.0](https://github.com/jdx/hk/compare/v2.15.0..v2.16.0) - 2026-12-07

### 🚀 Features

- **(builtins)** add cargo_test to run Rust tests by [@jdx](https://github.com/jdx) in [#1994](https://github.com/jdx/hk/pull/1994)
- **(builtins)** add bun_check and bun_test by [@jdx](https://github.com/jdx) in [#1995](https://github.com/jdx/hk/pull/1995)
- **(builtins)** add pyrefly and zuban Python type checkers by [@jdx](https://github.com/jdx) in [#2002](https://github.com/jdx/hk/pull/2002)
- **(builtins)** report osv_scanner findings as diagnostics by [@jdx](https://github.com/jdx) in [#2003](https://github.com/jdx/hk/pull/2003)
- **(builtins)** add xcodebuild builtin formatted by xcbeautify by [@jdx](https://github.com/jdx) in [#2009](https://github.com/jdx/hk/pull/2009)
- **(step)** add clean_git_env to keep a step's git commands off the hook's repository by [@jdx](https://github.com/jdx) in [#2025](https://github.com/jdx/hk/pull/2025)

### 🐛 Bug Fixes

- **(builtins)** create temp files under TMPDIR on macOS by [@jdx](https://github.com/jdx) in [#1984](https://github.com/jdx/hk/pull/1984)
- **(builtins)** don't treat Rust inner attributes as shebangs by [@jdx](https://github.com/jdx) in [#1992](https://github.com/jdx/hk/pull/1992)
- **(builtins)** let the pkl builtin check configs that use hk: imports by [@jdx](https://github.com/jdx) in [#2004](https://github.com/jdx/hk/pull/2004)
- **(check)** refuse to write a --sarif report missing a failed step's findings by [@jdx](https://github.com/jdx) in [#2006](https://github.com/jdx/hk/pull/2006)
- **(config)** show the missing amends hint when pklr reports an unknown hk type by [@jdx](https://github.com/jdx) in [#2013](https://github.com/jdx/hk/pull/2013)
- **(hook)** run in repositories that use the SHA-256 object format by [@jdx](https://github.com/jdx) in [#1986](https://github.com/jdx/hk/pull/1986)
- **(pkl)** load hk: imports in builds that skip pkl:gen, such as Homebrew by [@jdx](https://github.com/jdx) in [#2028](https://github.com/jdx/hk/pull/2028)
- **(stash)** stop hanging when a stashed text file is not valid UTF-8 by [@jdx](https://github.com/jdx) in [#2023](https://github.com/jdx/hk/pull/2023)
- **(step)** keep hidden steps silent in CI and piped output by [@jdx](https://github.com/jdx) in [#1988](https://github.com/jdx/hk/pull/1988)
- **(step)** wait for cancelled steps before exiting after a fail-fast abort by [@jdx](https://github.com/jdx) in [#1987](https://github.com/jdx/hk/pull/1987)

### 🧪 Testing

- **(step)** make drain_jobs tests independent of scheduling and sleep timing by [@jdx](https://github.com/jdx) in [#1990](https://github.com/jdx/hk/pull/1990)

### 🛡️ Security

- **(check)** keep rule titles and security severity in the --sarif report by [@jdx](https://github.com/jdx) in [#2005](https://github.com/jdx/hk/pull/2005)
- **(config)** add HK_QUIET and hk.quiet to quiet git hooks by [@jdx](https://github.com/jdx) in [#1985](https://github.com/jdx/hk/pull/1985)
- **(deps)** update mise tools by [@renovate[bot]](https://github.com/renovate[bot]) in [#2020](https://github.com/jdx/hk/pull/2020)

### 🔍 Other Changes

- **(ci)** link discussions on same-repository merges by [@jdx](https://github.com/jdx) in [#1982](https://github.com/jdx/hk/pull/1982)
- **(release)** publish the crate with crates.io trusted publishing by [@jdx](https://github.com/jdx) in [#2000](https://github.com/jdx/hk/pull/2000)
- run cargo-deny from mise.lock and drop the chrono-tz ignore by [@jdx](https://github.com/jdx) in [#1970](https://github.com/jdx/hk/pull/1970)
- install new mise releases immediately so downloads retry GitHub's status 618 by [@jdx](https://github.com/jdx) in [#1983](https://github.com/jdx/hk/pull/1983)
- keep mise's 24h release age and require 2026.12.0 with min_version by [@jdx](https://github.com/jdx) in [#1989](https://github.com/jdx/hk/pull/1989)
- measure the merge base when the perf gate has no baseline for it by [@jdx](https://github.com/jdx) in [#1981](https://github.com/jdx/hk/pull/1981)
- repair the eslint lock digest so benchmark-refresh can install its tools by [@jdx](https://github.com/jdx) in [#2007](https://github.com/jdx/hk/pull/2007)
- give each mbx job its own Namespace cache tag by [@jdx](https://github.com/jdx) in [#2011](https://github.com/jdx/hk/pull/2011)
- share one Namespace cache tag per OS between the mbx jobs by [@jdx](https://github.com/jdx) in [#2012](https://github.com/jdx/hk/pull/2012)
- give msrv its own Namespace cache tag by [@jdx](https://github.com/jdx) in [#2016](https://github.com/jdx/hk/pull/2016)

### 📦️ Dependency Updates

- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1971](https://github.com/jdx/hk/pull/1971)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1974](https://github.com/jdx/hk/pull/1974)
- update jdx/packslip action to v1.11.5 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1975](https://github.com/jdx/hk/pull/1975)
- update jdx crates by [@renovate[bot]](https://github.com/renovate[bot]) in [#1960](https://github.com/jdx/hk/pull/1960)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1976](https://github.com/jdx/hk/pull/1976)
- bump mbx to 2.0.0 and the mbx action to 1.8.0 by [@jdx](https://github.com/jdx) in [#2010](https://github.com/jdx/hk/pull/2010)
- update rust crate pklr to v7 by [@renovate[bot]](https://github.com/renovate[bot]) in [#2015](https://github.com/jdx/hk/pull/2015)
- update serde_json to 1.0.157 for RUSTSEC-2026-0649 and -0650 by [@jdx](https://github.com/jdx) in [#2017](https://github.com/jdx/hk/pull/2017)
- update github actions by [@renovate[bot]](https://github.com/renovate[bot]) in [#2019](https://github.com/jdx/hk/pull/2019)
- update rust crate xx to v2.7.0 by [@renovate[bot]](https://github.com/renovate[bot]) in [#2021](https://github.com/jdx/hk/pull/2021)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#2022](https://github.com/jdx/hk/pull/2022)
- update rust crate windows-sys to 0.101 by [@renovate[bot]](https://github.com/renovate[bot]) in [#2027](https://github.com/jdx/hk/pull/2027)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#2029](https://github.com/jdx/hk/pull/2029)

## [2.15.0](https://github.com/jdx/hk/compare/v2.14.0..v2.15.0) - 2026-11-30

### 🚀 Features

- **(builtins)** add gh_actions_lock to keep GitHub's Actions lockfile complete by [@jdx](https://github.com/jdx) in [#1922](https://github.com/jdx/hk/pull/1922)
- **(builtins)** add detekt Kotlin static analyzer by [@jdx](https://github.com/jdx) in [#1932](https://github.com/jdx/hk/pull/1932)
- **(builtins)** add rstcheck for reStructuredText by [@jdx](https://github.com/jdx) in [#1929](https://github.com/jdx/hk/pull/1929)
- **(builtins)** add snakemake and snakefmt by [@jdx](https://github.com/jdx) in [#1956](https://github.com/jdx/hk/pull/1956)
- **(builtins)** add csharpier C# formatter by [@jdx](https://github.com/jdx) in [#1958](https://github.com/jdx/hk/pull/1958)
- **(builtins)** add roslynator C# analyzer by [@jdx](https://github.com/jdx) in [#1957](https://github.com/jdx/hk/pull/1957)
- **(builtins)** add spectral API linter by [@jdx](https://github.com/jdx) in [#1955](https://github.com/jdx/hk/pull/1955)
- **(builtins)** add cppcheck by [@jdx](https://github.com/jdx) in [#1954](https://github.com/jdx/hk/pull/1954)
- **(check)** report findings as GitHub annotations and GitLab Code Quality by [@jdx](https://github.com/jdx) in [#1938](https://github.com/jdx/hk/pull/1938)
- **(hook)** add per-hook jobs and hide_when_done settings by [@jdx](https://github.com/jdx) in [#1933](https://github.com/jdx/hk/pull/1933)
- **(hook)** write each step's output summary to its own file by [@jdx](https://github.com/jdx) in [#1943](https://github.com/jdx/hk/pull/1943)
- **(init)** add the detected linters' mise tools to mise.toml and hint mise use for missing tools by [@jdx](https://github.com/jdx) in [#1939](https://github.com/jdx/hk/pull/1939)
- **(pkl)** load hk's modules through hk: URIs and an hk read external reader by [@jdx](https://github.com/jdx) in [#1912](https://github.com/jdx/hk/pull/1912)

### 🐛 Bug Fixes

- **(benchmark)** restore the uv dependency locks for black and mypy by [@jdx](https://github.com/jdx) in [#1927](https://github.com/jdx/hk/pull/1927)
- **(builtins)** skip Git LFS files in check_added_large_files by [@jdx](https://github.com/jdx) in [#1934](https://github.com/jdx/hk/pull/1934)
- **(builtins)** lint *.Dockerfile, lowercase and Containerfile names with hadolint by [@jdx](https://github.com/jdx) in [#1953](https://github.com/jdx/hk/pull/1953)
- **(ci)** run the cache benchmark on the mbx that CI uses by [@jdx](https://github.com/jdx) in [#1926](https://github.com/jdx/hk/pull/1926)
- **(config)** reload config when an optional import* file without a wildcard is created by [@jdx](https://github.com/jdx) in [#1946](https://github.com/jdx/hk/pull/1946)
- **(hook)** check every ref updated by a multi-ref pre-push by [@jdx](https://github.com/jdx) in [#1924](https://github.com/jdx/hk/pull/1924)
- **(hook)** stop read-only runs from locking and rewriting the git index by [@jdx](https://github.com/jdx) in [#1928](https://github.com/jdx/hk/pull/1928)
- **(hook)** write every step's summary to output.log on each run by [@jdx](https://github.com/jdx) in [#1940](https://github.com/jdx/hk/pull/1940)
- **(run)** don't wait on stdin in pre-push when --from-ref and --to-ref are given by [@jdx](https://github.com/jdx) in [#1923](https://github.com/jdx/hk/pull/1923)
- **(step)** batch pnpm exec and npx commands to the Windows cmd.exe limit by [@jdx](https://github.com/jdx) in [#1935](https://github.com/jdx/hk/pull/1935)

### 🛡️ Security

- **(builtins)** add bandit Python security linter by [@jdx](https://github.com/jdx) in [#1931](https://github.com/jdx/hk/pull/1931)
- **(builtins)** add clj_kondo and cljstyle for Clojure by [@jdx](https://github.com/jdx) in [#1930](https://github.com/jdx/hk/pull/1930)
- **(deps)** update github actions by [@renovate[bot]](https://github.com/renovate[bot]) in [#1963](https://github.com/jdx/hk/pull/1963)
- show how to run hk in GitHub Actions with jdx/hk-action by [@jdx](https://github.com/jdx) in [#1941](https://github.com/jdx/hk/pull/1941)

### 🔍 Other Changes

- **(ci)** pin CSharpier to the .NET 10-compatible release by [@jdx](https://github.com/jdx) in [#1961](https://github.com/jdx/hk/pull/1961)
- **(ci)** install .NET 11 beside .NET 10 so CSharpier can stay current by [@jdx](https://github.com/jdx) in [#1967](https://github.com/jdx/hk/pull/1967)
- **(ci)** prune stale download-artifact entry from actions.lock by [@jdx](https://github.com/jdx) in [#1968](https://github.com/jdx/hk/pull/1968)
- **(ci)** reinstall .NET 11 when the cached install has no runtime by [@jdx](https://github.com/jdx) in [#1969](https://github.com/jdx/hk/pull/1969)
- **(release)** stop crediting @jdx in release notes and show commit coverage by [@jdx](https://github.com/jdx) in [#1942](https://github.com/jdx/hk/pull/1942)
- use jdx/workflows link-discussions by [@claude](https://github.com/claude) in [3abd1f2](https://github.com/jdx/hk/commit/3abd1f2916f1a7a3c9c04bb3b201094f8350f752)
- add caller concurrency to link-discussions by [@claude](https://github.com/claude) in [0bd7b7a](https://github.com/jdx/hk/commit/0bd7b7aac7b549c905694e9fe49cc58f0abef2be)
- add GitHub Actions workflow lockfile by [@claude](https://github.com/claude) in [6a46a6f](https://github.com/jdx/hk/commit/6a46a6f76b7fd603a0a24c72cddeba764beb09f3)
- set up Entire graph, brain and search for agents by [@jdx](https://github.com/jdx) in [#1936](https://github.com/jdx/hk/pull/1936)
- record instruction counts for validate and check benchmarks by [@jdx](https://github.com/jdx) in [#1937](https://github.com/jdx/hk/pull/1937)
- remove jouet by [@jdx](https://github.com/jdx) in [#1944](https://github.com/jdx/hk/pull/1944)

### 📦️ Dependency Updates

- update dependency jouet to v0.0.5 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1900](https://github.com/jdx/hk/pull/1900)
- update embarkstudios/cargo-deny-action action to v2.1.2 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1901](https://github.com/jdx/hk/pull/1901)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1902](https://github.com/jdx/hk/pull/1902)
- update dependency communique to latest by [@renovate[bot]](https://github.com/renovate[bot]) in [#1905](https://github.com/jdx/hk/pull/1905)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1906](https://github.com/jdx/hk/pull/1906)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1907](https://github.com/jdx/hk/pull/1907)
- update jdx/renovate-config workflows to v1.2.1 by jdx in [2308889](https://github.com/jdx/hk/commit/23088896983ae18fd1a4dac5ee54ae50eee585e6)
- update jdx crates by [@renovate[bot]](https://github.com/renovate[bot]) in [#1904](https://github.com/jdx/hk/pull/1904)
- update mise tools by [@renovate[bot]](https://github.com/renovate[bot]) in [#1964](https://github.com/jdx/hk/pull/1964)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1966](https://github.com/jdx/hk/pull/1966)
- update dependency @testing-library/jest-dom to v8 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1965](https://github.com/jdx/hk/pull/1965)

### New Contributors

- @claude made their first contribution
- @ made their first contribution

## [2.14.0](https://github.com/jdx/hk/compare/v2.13.0..v2.14.0) - 2026-11-23

### 🚀 Features

- **(builtins)** add hk_validate builtin to fail on config warnings by [@jdx](https://github.com/jdx) in [#1862](https://github.com/jdx/hk/pull/1862)
- **(builtins)** report ox_lint findings as diagnostics by [@jdx](https://github.com/jdx) in [#1871](https://github.com/jdx/hk/pull/1871)
- **(builtins)** add bun_fmt formatter by [@jdx](https://github.com/jdx) in [#1870](https://github.com/jdx/hk/pull/1870)
- **(builtins)** add scan = "staged" option to betterleaks by [@jdx](https://github.com/jdx) in [#1878](https://github.com/jdx/hk/pull/1878)
- **(builtins)** scan every pushed commit for secrets with scan = "commits" by [@jdx](https://github.com/jdx) in [#1880](https://github.com/jdx/hk/pull/1880)
- **(builtins)** add keep_sorted, cspell and cspell_commit_message builtins by [@jdx](https://github.com/jdx) in [#1898](https://github.com/jdx/hk/pull/1898)
- **(step)** add recheck_after_fix to rerun checks a later fix changed by [@jdx](https://github.com/jdx) in [#1891](https://github.com/jdx/hk/pull/1891)

### 🐛 Bug Fixes

- **(builtins)** keep empty files empty when fixing with tofu, terraform and other stdin formatters by [@jdx](https://github.com/jdx) in [#1874](https://github.com/jdx/hk/pull/1874)
- **(install)** let steps call mise from the global --mise launcher by [@jdx](https://github.com/jdx) in [#1875](https://github.com/jdx/hk/pull/1875)
- **(install)** start the per-repo --mise launcher without mise on PATH by [@jdx](https://github.com/jdx) in [#1883](https://github.com/jdx/hk/pull/1883)
- **(stash)** stop a nested hk from waiting on the stash lock during stash recovery by [@jdx](https://github.com/jdx) in [#1852](https://github.com/jdx/hk/pull/1852)
- **(stash)** stop a stash restore from starting a nested hk through post-checkout by [@jdx](https://github.com/jdx) in [#1869](https://github.com/jdx/hk/pull/1869)
- **(stash)** keep intent-to-add files out of the commit with stash = "none" by [@jdx](https://github.com/jdx) in [#1884](https://github.com/jdx/hk/pull/1884)
- **(step)** stop adding GIT_WORK_TREE to steps without a dir by [@jdx](https://github.com/jdx) in [#1889](https://github.com/jdx/hk/pull/1889)

### 🛡️ Security

- **(deps)** update mise tools by [@renovate[bot]](https://github.com/renovate[bot]) in [#1854](https://github.com/jdx/hk/pull/1854)
- **(deps)** update dependency jouet to v0.0.4 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1859](https://github.com/jdx/hk/pull/1859)

### 🔍 Other Changes

- **(deps)** update url to 2.5.9 by [@jdx](https://github.com/jdx) in [#1893](https://github.com/jdx/hk/pull/1893)
- **(entire)** remove trail runners by [@jdx](https://github.com/jdx) in [8cfa90f](https://github.com/jdx/hk/commit/8cfa90f29acabe83d544ce7e904d86fa1d7c80ad)
- remove the pull_request_target workflows by [@jdx](https://github.com/jdx) in [#1876](https://github.com/jdx/hk/pull/1876)

### 📦️ Dependency Updates

- update github actions by [@renovate[bot]](https://github.com/renovate[bot]) in [#1853](https://github.com/jdx/hk/pull/1853)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1856](https://github.com/jdx/hk/pull/1856)
- update dependency jsdom to v31 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1855](https://github.com/jdx/hk/pull/1855)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1860](https://github.com/jdx/hk/pull/1860)
- ignore unmaintained chrono advisories in cargo-deny by [@jdx](https://github.com/jdx) in [#1868](https://github.com/jdx/hk/pull/1868)
- update rust crate pklr to v6.0.4 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1858](https://github.com/jdx/hk/pull/1858)
- update mise tools by [@renovate[bot]](https://github.com/renovate[bot]) in [#1895](https://github.com/jdx/hk/pull/1895)
- update github actions by [@renovate[bot]](https://github.com/renovate[bot]) in [#1894](https://github.com/jdx/hk/pull/1894)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1896](https://github.com/jdx/hk/pull/1896)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1899](https://github.com/jdx/hk/pull/1899)

## [2.13.0](https://github.com/jdx/hk/compare/v2.12.0..v2.13.0) - 2026-11-16

### 🚀 Features

- **(run)** expose --from-ref/--to-ref to steps by [@jdx](https://github.com/jdx) in [#1830](https://github.com/jdx/hk/pull/1830)
- **(step)** skip a check that already passed on the same file contents by [@jdx](https://github.com/jdx) in [#1835](https://github.com/jdx/hk/pull/1835)

### 🐛 Bug Fixes

- **(builtins)** run terraform_validate and tofu_validate on Windows by [@jdx](https://github.com/jdx) in [#1839](https://github.com/jdx/hk/pull/1839)
- **(builtins)** detect uv run --script shebangs as Python by [@jdx](https://github.com/jdx) in [#1847](https://github.com/jdx/hk/pull/1847)

### 📚 Documentation

- bring the pirate hooks guide up to date with stash refs and hook timeouts by [@jdx](https://github.com/jdx) in [#1845](https://github.com/jdx/hk/pull/1845)
- only accept bug reports from real use by [@jdx](https://github.com/jdx) in [28ca043](https://github.com/jdx/hk/commit/28ca04383503b2119b876a47c195656854deb8af)

### 🛡️ Security

- **(ci)** stop cargo-deny advisories from blocking unrelated PRs by [@jdx](https://github.com/jdx) in [#1842](https://github.com/jdx/hk/pull/1842)

### 🔍 Other Changes

- **(ci)** migrate lock workflows to GitHub App client IDs by [@jdx](https://github.com/jdx) in [#1849](https://github.com/jdx/hk/pull/1849)
- key the bats tool cache on mise.toml and mise.lock by [@jdx](https://github.com/jdx) in [#1841](https://github.com/jdx/hk/pull/1841)
- email when the docs build fails on the default branch by [@jdx](https://github.com/jdx) in [#1848](https://github.com/jdx/hk/pull/1848)

### 📦️ Dependency Updates

- update jdx/mise-action action to v5.2.6 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1831](https://github.com/jdx/hk/pull/1831)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1832](https://github.com/jdx/hk/pull/1832)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1834](https://github.com/jdx/hk/pull/1834)
- update dependency uv to v0.13.7 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1837](https://github.com/jdx/hk/pull/1837)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1838](https://github.com/jdx/hk/pull/1838)
- update rust crate pklr to v6 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1850](https://github.com/jdx/hk/pull/1850)

## [2.12.0](https://github.com/jdx/hk/compare/v2.11.1..v2.12.0) - 2026-11-09

### 🚀 Features

- **(builtins)** validate conventional commit scopes by [@jonahsnider](https://github.com/jonahsnider) in [#1817](https://github.com/jdx/hk/pull/1817)

### 🐛 Bug Fixes

- **(hook)** report the signal when a run is stopped by SIGTERM or SIGHUP by [@jdx](https://github.com/jdx) in [#1814](https://github.com/jdx/hk/pull/1814)
- **(install)** install script shims with --legacy when hooks are configured globally by [@jdx](https://github.com/jdx) in [#1828](https://github.com/jdx/hk/pull/1828)
- **(stash)** restore hk's stash entry when git stash list fails by [@jdx](https://github.com/jdx) in [#1827](https://github.com/jdx/hk/pull/1827)

### 🛡️ Security

- **(deps)** update github actions by [@renovate[bot]](https://github.com/renovate[bot]) in [#1820](https://github.com/jdx/hk/pull/1820)

### 🔍 Other Changes

- release weekly instead of daily by [@jdx](https://github.com/jdx) in [#1811](https://github.com/jdx/hk/pull/1811)

### 📦️ Dependency Updates

- update rust crate usage-rs to v7.2.0 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1810](https://github.com/jdx/hk/pull/1810)
- update rust crate usage-rs to v7.3.0 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1818](https://github.com/jdx/hk/pull/1818)
- update mise tools by [@renovate[bot]](https://github.com/renovate[bot]) in [#1821](https://github.com/jdx/hk/pull/1821)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1822](https://github.com/jdx/hk/pull/1822)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1823](https://github.com/jdx/hk/pull/1823)

### New Contributors

- @jonahsnider made their first contribution in [#1817](https://github.com/jdx/hk/pull/1817)

## [2.11.1](https://github.com/jdx/hk/compare/v2.11.0..v2.11.1) - 2026-11-03

### 🐛 Bug Fixes

- **(stash)** read hk's own pathspecs as written under GIT_LITERAL_PATHSPECS by [@jdx](https://github.com/jdx) in [#1796](https://github.com/jdx/hk/pull/1796)

### 📚 Documentation

- **(contributing)** remove the AI reply restriction by [@jdx](https://github.com/jdx) in [#1802](https://github.com/jdx/hk/pull/1802)

### 🛡️ Security

- **(deps)** update github actions by [@renovate[bot]](https://github.com/renovate[bot]) in [#1797](https://github.com/jdx/hk/pull/1797)
- **(deps)** update mise tools by [@renovate[bot]](https://github.com/renovate[bot]) in [#1798](https://github.com/jdx/hk/pull/1798)

### 🔍 Other Changes

- set up jouet for agents by [@jdx](https://github.com/jdx) in [#1805](https://github.com/jdx/hk/pull/1805)

### 📦️ Dependency Updates

- update rust crate usage-rs to v7.1.5 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1794](https://github.com/jdx/hk/pull/1794)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1799](https://github.com/jdx/hk/pull/1799)
- update jdx/mr-boxington-action action to v1.7.3 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1800](https://github.com/jdx/hk/pull/1800)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1801](https://github.com/jdx/hk/pull/1801)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1803](https://github.com/jdx/hk/pull/1803)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1804](https://github.com/jdx/hk/pull/1804)
- update rust crate pklr to v5.2.3 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1806](https://github.com/jdx/hk/pull/1806)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1807](https://github.com/jdx/hk/pull/1807)
- update mise tools by [@renovate[bot]](https://github.com/renovate[bot]) in [#1808](https://github.com/jdx/hk/pull/1808)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1809](https://github.com/jdx/hk/pull/1809)

## [2.11.0](https://github.com/jdx/hk/compare/v2.10.0..v2.11.0) - 2026-11-01

### 🚀 Features

- **(builtins)** report diagnostics from clippy, ruff, eslint, tsc, shellcheck, pyright, biome and golangci-lint by [@jdx](https://github.com/jdx) in [#1791](https://github.com/jdx/hk/pull/1791)

### 🐛 Bug Fixes

- **(stash)** restore unstaged-deleted files while pre-commit checks run by [@jdx](https://github.com/jdx) in [#1789](https://github.com/jdx/hk/pull/1789)

### 📚 Documentation

- **(builtins)** show how to install each builtin's tool with mise by [@jdx](https://github.com/jdx) in [#1785](https://github.com/jdx/hk/pull/1785)

### 🔍 Other Changes

- add Entire's StopFailure hook for Claude Code by [@jdx](https://github.com/jdx) in [#1792](https://github.com/jdx/hk/pull/1792)

### 📦️ Dependency Updates

- update rust crate usage-rs to v7.1.4 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1787](https://github.com/jdx/hk/pull/1787)
- update libz-sys to 1.1.31 for RUSTSEC-2026-0418 by [@jdx](https://github.com/jdx) in [#1793](https://github.com/jdx/hk/pull/1793)

## [2.10.0](https://github.com/jdx/hk/compare/v2.9.0..v2.10.0) - 2026-10-29

### 🚀 Features

- **(builtins)** add pyright builtin by [@illesnagy1](https://github.com/illesnagy1) in [#1775](https://github.com/jdx/hk/pull/1775)
- **(builtins)** add protolint builtin by [@illesnagy1](https://github.com/illesnagy1) in [#1777](https://github.com/jdx/hk/pull/1777)
- **(builtins)** add phpstan linter builtin by [@illesnagy1](https://github.com/illesnagy1) in [#1778](https://github.com/jdx/hk/pull/1778)
- **(builtins)** add dotenv-linter as a builtin by [@illesnagy1](https://github.com/illesnagy1) in [#1779](https://github.com/jdx/hk/pull/1779)
- **(builtins)** add osv dependency vulnerability scanner builtin by [@illesnagy1](https://github.com/illesnagy1) in [#1782](https://github.com/jdx/hk/pull/1782)
- **(hook)** fail a hook that runs past its timeout by [@jdx](https://github.com/jdx) in [#1776](https://github.com/jdx/hk/pull/1776)
- **(pre-push)** print reminder of stdin format if stdin contains malformed lines by [@connormharris](https://github.com/connormharris) in [#1781](https://github.com/jdx/hk/pull/1781)

### 🛡️ Security

- **(builtins)** add trufflehog secret scanner builtin by [@illesnagy1](https://github.com/illesnagy1) in [#1774](https://github.com/jdx/hk/pull/1774)

### 📦️ Dependency Updates

- update dependency aube to latest by [@renovate[bot]](https://github.com/renovate[bot]) in [#1765](https://github.com/jdx/hk/pull/1765)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1771](https://github.com/jdx/hk/pull/1771)

## [2.9.0](https://github.com/jdx/hk/compare/v2.8.2..v2.9.0) - 2026-10-26

### 🚀 Features

- **(builtins)** format zsh startup files and zsh-shebang scripts with shfmt by [@sahidvelji](https://github.com/sahidvelji) in [#1759](https://github.com/jdx/hk/pull/1759)
- **(builtins)** opentofu-validate builtin by [@illesnagy1](https://github.com/illesnagy1) in [#1766](https://github.com/jdx/hk/pull/1766)

### 🐛 Bug Fixes

- **(ci)** publish crate with generated Pkl files and email on release failure by [@jdx](https://github.com/jdx) in [#1770](https://github.com/jdx/hk/pull/1770)

### 📦️ Dependency Updates

- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1762](https://github.com/jdx/hk/pull/1762)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1768](https://github.com/jdx/hk/pull/1768)

## [2.8.2](https://github.com/jdx/hk/compare/v2.8.1..v2.8.2) - 2026-10-26

### 🐛 Bug Fixes

- **(cache)** write config cache files atomically by [@zachbornheimer](https://github.com/zachbornheimer) in [#1750](https://github.com/jdx/hk/pull/1750)
- **(check)** resolve file arguments from the directory hk was run in by [@jdx](https://github.com/jdx) in [#1754](https://github.com/jdx/hk/pull/1754)
- **(pkl)** embed the Pkl package in cargo install builds by [@jdx](https://github.com/jdx) in [#1755](https://github.com/jdx/hk/pull/1755)

### 🧪 Testing

- stop macOS CI flaking on fixed bats timeouts by [@jdx](https://github.com/jdx) in [#1756](https://github.com/jdx/hk/pull/1756)

### 🛡️ Security

- **(install)** name the git config file global hooks were written to by [@sahidvelji](https://github.com/sahidvelji) in [#1758](https://github.com/jdx/hk/pull/1758)

### 🔍 Other Changes

- use the runner's JDK for builtin tests instead of mise java by [@jdx](https://github.com/jdx) in [#1764](https://github.com/jdx/hk/pull/1764)

### 📦️ Dependency Updates

- update jdx crates by [@renovate[bot]](https://github.com/renovate[bot]) in [#1751](https://github.com/jdx/hk/pull/1751)
- update rust crate usage-rs to v7.1.2 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1757](https://github.com/jdx/hk/pull/1757)
- update mise tools by [@renovate[bot]](https://github.com/renovate[bot]) in [#1761](https://github.com/jdx/hk/pull/1761)
- update jdx crates by [@renovate[bot]](https://github.com/renovate[bot]) in [#1763](https://github.com/jdx/hk/pull/1763)
- update github actions by [@renovate[bot]](https://github.com/renovate[bot]) in [#1760](https://github.com/jdx/hk/pull/1760)

### New Contributors

- @zachbornheimer made their first contribution in [#1750](https://github.com/jdx/hk/pull/1750)

## [2.8.1](https://github.com/jdx/hk/compare/v2.8.0..v2.8.1) - 2026-10-23

### 🐛 Bug Fixes

- **(builtins)** ryl_markdown deprecation warning by [@illesnagy1](https://github.com/illesnagy1) in [#1741](https://github.com/jdx/hk/pull/1741)
- **(ci)** skip unrelated old release tags when commenting fixed-in releases by [@jdx](https://github.com/jdx) in [#1744](https://github.com/jdx/hk/pull/1744)
- **(stash)** keep hk's stash entry off the stack shared by linked worktrees by [@jdx](https://github.com/jdx) in [#1747](https://github.com/jdx/hk/pull/1747)

### 🛡️ Security

- **(deps)** update communique, mr-boxington in mise.lock by [@jdx](https://github.com/jdx) in [#1743](https://github.com/jdx/hk/pull/1743)

### 🔍 Other Changes

- use jdx/workflows retry action by [@jdx](https://github.com/jdx) in [#1748](https://github.com/jdx/hk/pull/1748)

### 📦️ Dependency Updates

- update rust crate usage-rs to v7.1.1 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1749](https://github.com/jdx/hk/pull/1749)

## [2.8.0](https://github.com/jdx/hk/compare/v2.7.1..v2.8.0) - 2026-10-20

### 🚀 Features

- **(builtins)** add mise_config_dir to format global mise config repositories by [@jdx](https://github.com/jdx) in [#1733](https://github.com/jdx/hk/pull/1733)
- **(builtins)** add ryl_format and ryl_markdown_format formatters by [@jdx](https://github.com/jdx) in [#1737](https://github.com/jdx/hk/pull/1737)

### 🐛 Bug Fixes

- **(builtins)** pin ansible-lint test stub to Python 3.14 by [@jdx](https://github.com/jdx) in [#1732](https://github.com/jdx/hk/pull/1732)
- **(builtins)** keep `hk test` passing when commit signing is configured by [@jdx](https://github.com/jdx) in [#1735](https://github.com/jdx/hk/pull/1735)

### 🛡️ Security

- **(deps)** update mise tools by [@renovate[bot]](https://github.com/renovate[bot]) in [#1738](https://github.com/jdx/hk/pull/1738)

### 📦️ Dependency Updates

- update jdx crates by [@renovate[bot]](https://github.com/renovate[bot]) in [#1729](https://github.com/jdx/hk/pull/1729)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1728](https://github.com/jdx/hk/pull/1728)
- update rust crate serde-saphyr to v2 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1740](https://github.com/jdx/hk/pull/1740)
- update github actions by [@renovate[bot]](https://github.com/renovate[bot]) in [#1739](https://github.com/jdx/hk/pull/1739)
- update webpki-root-certs and rustls-webpki for eMudhra CA revocation by [@jdx](https://github.com/jdx) in [#1742](https://github.com/jdx/hk/pull/1742)

## [2.7.1](https://github.com/jdx/hk/compare/v2.7.0..v2.7.1) - 2026-10-19

### 🐛 Bug Fixes

- **(builtins)** don't fail vp_check, vp_fmt and vp_lint when no files match by [@jdx](https://github.com/jdx) in [#1716](https://github.com/jdx/hk/pull/1716)
- **(builtins)** skip lockfiles oxfmt rejects on stdin in check_diff by [@jdx](https://github.com/jdx) in [#1717](https://github.com/jdx/hk/pull/1717)
- **(builtins)** respect standard_rb exclusions for explicit paths by [@beauraF](https://github.com/beauraF) in [#1719](https://github.com/jdx/hk/pull/1719)
- **(hook)** stash unstaged changes in the global pre-commit hook by [@jdx](https://github.com/jdx) in [#1715](https://github.com/jdx/hk/pull/1715)

### 🛡️ Security

- **(docs)** make sponsor logos visible in light mode by [@jdx](https://github.com/jdx) in [#1727](https://github.com/jdx/hk/pull/1727)
- **(init)** emit editorconfig_checker as a valid Builtins identifier by [@jdx](https://github.com/jdx) in [#1726](https://github.com/jdx/hk/pull/1726)
- **(migrate)** read pre-commit configs with serde-saphyr by [@jdx](https://github.com/jdx) in [#1723](https://github.com/jdx/hk/pull/1723)

### 🔍 Other Changes

- pin perf-runner image by tag and stop automerging it by [@jdx](https://github.com/jdx) in [#1720](https://github.com/jdx/hk/pull/1720)

### 📦️ Dependency Updates

- update rust crate xx to v2.6.3 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1721](https://github.com/jdx/hk/pull/1721)
- bump zip to 9 and unblock cargo-deny by [@jdx](https://github.com/jdx) in [#1722](https://github.com/jdx/hk/pull/1722)
- update jdx crates by [@renovate[bot]](https://github.com/renovate[bot]) in [#1725](https://github.com/jdx/hk/pull/1725)

## [2.7.0](https://github.com/jdx/hk/compare/v2.6.0..v2.7.0) - 2026-10-16

### 🚀 Features

- **(builtins)** report jactionlint findings as SARIF and apply its fixes by [@jdx](https://github.com/jdx) in [#1687](https://github.com/jdx/hk/pull/1687)
- **(builtins)** add Herb formatter and linter by [@beauraF](https://github.com/beauraF) in [#1706](https://github.com/jdx/hk/pull/1706)
- **(builtins)** add ansible-lint linter by [@illesnagy1](https://github.com/illesnagy1) in [#1707](https://github.com/jdx/hk/pull/1707)
- **(builtins)** add packer fmt formatter by [@illesnagy1](https://github.com/illesnagy1) in [#1708](https://github.com/jdx/hk/pull/1708)
- **(step)** add profile_condition to enable steps with and/or/not over profiles by [@jdx](https://github.com/jdx) in [#1684](https://github.com/jdx/hk/pull/1684)
- **(validate)** add --json output and --deny-warnings to fail on warnings by [@jdx](https://github.com/jdx) in [#1699](https://github.com/jdx/hk/pull/1699)

### 🐛 Bug Fixes

- **(builtins)** stop passing file arguments to brakeman by [@beauraF](https://github.com/beauraF) in [#1704](https://github.com/jdx/hk/pull/1704)
- **(config)** keep output.log, hk.log and patches in the repository's git dir by [@jdx](https://github.com/jdx) in [#1705](https://github.com/jdx/hk/pull/1705)
- **(step)** show rendered findings instead of raw SARIF in failed check output by [@jdx](https://github.com/jdx) in [#1695](https://github.com/jdx/hk/pull/1695)

### 📚 Documentation

- refresh competitor benchmark for v2.6.0 by [@jdx](https://github.com/jdx) in [#1688](https://github.com/jdx/hk/pull/1688)

### 🛡️ Security

- **(ci)** remove claude-code-action workflow by [@jdx](https://github.com/jdx) in [#1694](https://github.com/jdx/hk/pull/1694)
- **(deps)** update mise tools by [@renovate[bot]](https://github.com/renovate[bot]) in [#1689](https://github.com/jdx/hk/pull/1689)
- **(deps)** bump jactionlint to 2.2.0 and mbx to 1.24.0 by [@jdx](https://github.com/jdx) in [#1700](https://github.com/jdx/hk/pull/1700)
- recommend oxfmt over prettier in examples and getting started by [@jdx](https://github.com/jdx) in [#1711](https://github.com/jdx/hk/pull/1711)

### 🔍 Other Changes

- **(release)** shorten minimum release age to 2 days by [@jdx](https://github.com/jdx) in [bd30b5d](https://github.com/jdx/hk/commit/bd30b5d7eb3de89e7824292f984beb2e23e19b5c)

### 📦️ Dependency Updates

- update github actions by [@renovate[bot]](https://github.com/renovate[bot]) in [#1690](https://github.com/jdx/hk/pull/1690)
- update actions/checkout action to v7 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1691](https://github.com/jdx/hk/pull/1691)
- update dependency preact to v11 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1692](https://github.com/jdx/hk/pull/1692)
- update node.js to v26.11.1 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1696](https://github.com/jdx/hk/pull/1696)
- update rustls to 0.23.46 by [@jdx](https://github.com/jdx) in [#1701](https://github.com/jdx/hk/pull/1701)
- update rust crate usage-rs to v7.0.1 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1702](https://github.com/jdx/hk/pull/1702)

### New Contributors

- @beauraF made their first contribution in [#1706](https://github.com/jdx/hk/pull/1706)

## [2.6.0](https://github.com/jdx/hk/compare/v2.5.0..v2.6.0) - 2026-10-12

### 🚀 Features

- **(builtins)** add Typst formatting and linting by [@jdx](https://github.com/jdx) in [#1646](https://github.com/jdx/hk/pull/1646)
- **(builtins)** add jactionlint builtin and lint this repo's workflows with it by [@jdx](https://github.com/jdx) in [#1663](https://github.com/jdx/hk/pull/1663)
- **(run)** print a success line after passing runs that show step output by [@jdx](https://github.com/jdx) in [#1678](https://github.com/jdx/hk/pull/1678)
- **(step)** type deno and bun scripts by shebang by [@jdx](https://github.com/jdx) in [#1680](https://github.com/jdx/hk/pull/1680)

### 🐛 Bug Fixes

- **(agent)** let the stop hook pass in projects without hk.pkl by [@jdx](https://github.com/jdx) in [#1649](https://github.com/jdx/hk/pull/1649)
- **(builtins)** use ryl check to avoid the bare ryl deprecation warning by [@jdx](https://github.com/jdx) in [#1655](https://github.com/jdx/hk/pull/1655)

### 📚 Documentation

- refresh competitor benchmark for v2.5.0 by [@jdx](https://github.com/jdx) in [#1656](https://github.com/jdx/hk/pull/1656)
- clarify builtin stubs and generated-file staging by [@zeitlinger](https://github.com/zeitlinger) in [#1652](https://github.com/jdx/hk/pull/1652)

### 🛡️ Security

- **(ci)** switch to jactionlint v2 and drop zizmor by [@jdx](https://github.com/jdx) in [#1682](https://github.com/jdx/hk/pull/1682)
- **(step)** detect lua and versioned interpreters by shebang by [@jdx](https://github.com/jdx) in [#1676](https://github.com/jdx/hk/pull/1676)
- require zizmor in final and fix import-codesign-certs version comment by [@jdx](https://github.com/jdx) in [#1679](https://github.com/jdx/hk/pull/1679)

### 🔍 Other Changes

- **(ci)** update pr-closer to v1.3.0 by [@jdx](https://github.com/jdx) in [521a44f](https://github.com/jdx/hk/commit/521a44ffae94bcf20075a68cb6b570b56f381def)
- **(pkl)** migrate to pklr v5 evaluator APIs by [@jdx](https://github.com/jdx) in [#1650](https://github.com/jdx/hk/pull/1650)
- update pr-closer policy by [@jdx](https://github.com/jdx) in [b0aaadf](https://github.com/jdx/hk/commit/b0aaadf9ba90c3358af80612f86f62f025aab94e)
- fix zizmor ref-version-mismatch for artifact actions by [@jdx](https://github.com/jdx) in [#1672](https://github.com/jdx/hk/pull/1672)
- add shared release fix notifications by [@jdx](https://github.com/jdx) in [#1673](https://github.com/jdx/hk/pull/1673)

### 📦️ Dependency Updates

- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1651](https://github.com/jdx/hk/pull/1651)
- update anthropics/claude-code-action action to v1.0.236 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1657](https://github.com/jdx/hk/pull/1657)
- update mise tools by [@renovate[bot]](https://github.com/renovate[bot]) in [#1658](https://github.com/jdx/hk/pull/1658)
- update jdx/mise-action action to v5 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1659](https://github.com/jdx/hk/pull/1659)
- update jdx/renovate-config action to v1.0.2 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1660](https://github.com/jdx/hk/pull/1660)
- update rust crate usage-rs to v6.12.1 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1661](https://github.com/jdx/hk/pull/1661)
- update dependency lefthook to v2.1.15 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1662](https://github.com/jdx/hk/pull/1662)
- update dependency uv to v0.12.21 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1665](https://github.com/jdx/hk/pull/1665)
- update anthropics/claude-code-action action to v1.0.237 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1664](https://github.com/jdx/hk/pull/1664)
- update rust crate clx to v3.0.4 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1666](https://github.com/jdx/hk/pull/1666)
- update rust crate demand to v2.4.0 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1668](https://github.com/jdx/hk/pull/1668)
- update rust crate pklr to v5.1.1 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1670](https://github.com/jdx/hk/pull/1670)
- update rust crate usage-rs to v7 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1674](https://github.com/jdx/hk/pull/1674)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1685](https://github.com/jdx/hk/pull/1685)

## [2.5.0](https://github.com/jdx/hk/compare/v2.4.0..v2.5.0) - 2026-10-04

### 🚀 Features

- **(builtins)** keep CRLF files CRLF in trailing_whitespace, newlines, and mixed_line_ending by [@jdx](https://github.com/jdx) in [#1621](https://github.com/jdx/hk/pull/1621)
- **(builtins)** report revive findings as diagnostics by [@jdx](https://github.com/jdx) in [#1626](https://github.com/jdx/hk/pull/1626)
- **(builtins)** report buf_lint and clang_format findings as diagnostics by [@jdx](https://github.com/jdx) in [#1627](https://github.com/jdx/hk/pull/1627)
- **(builtins)** report actionlint findings as diagnostics by [@jdx](https://github.com/jdx) in [#1623](https://github.com/jdx/hk/pull/1623)
- **(builtins)** report flake8 findings as diagnostics by [@jdx](https://github.com/jdx) in [#1624](https://github.com/jdx/hk/pull/1624)
- **(builtins)** report mypy, mado and six more linters as diagnostics by [@jdx](https://github.com/jdx) in [#1630](https://github.com/jdx/hk/pull/1630)
- **(config)** read column-less, prefixed and summarized output with the gcc diagnostic format by [@jdx](https://github.com/jdx) in [#1629](https://github.com/jdx/hk/pull/1629)
- **(init)** detect 47 more tools from their config files by [@jdx](https://github.com/jdx) in [#1576](https://github.com/jdx/hk/pull/1576)
- **(mcp)** let agents run checks on changed or unstaged files only by [@jdx](https://github.com/jdx) in [#1600](https://github.com/jdx/hk/pull/1600)
- **(mcp)** let agents run checks on staged files only by [@jdx](https://github.com/jdx) in [#1640](https://github.com/jdx/hk/pull/1640)
- **(test)** assert normalized diagnostics in step tests by [@jdx](https://github.com/jdx) in [#1622](https://github.com/jdx/hk/pull/1622)
- **(validate)** warn about misspelled properties, no-op depends, unmatchable globs and loose min_hk_version by [@jdx](https://github.com/jdx) in [#1590](https://github.com/jdx/hk/pull/1590)

### 🐛 Bug Fixes

- **(agent)** make --safe refuse a hook report with unknown or destructive effect by [@jdx](https://github.com/jdx) in [#1573](https://github.com/jdx/hk/pull/1573)
- **(agent)** make Claude Code and Codex Stop hooks block with a valid decision and exit 0 by [@jdx](https://github.com/jdx) in [#1604](https://github.com/jdx/hk/pull/1604)
- **(builtins)** check large files and case conflicts in binary files by [@jdx](https://github.com/jdx) in [#1571](https://github.com/jdx/hk/pull/1571)
- **(check)** fail on unknown --step names instead of passing after running no steps by [@jdx](https://github.com/jdx) in [#1603](https://github.com/jdx/hk/pull/1603)
- **(ci)** fail test:bats on a mistyped path or when no tests run by [@jdx](https://github.com/jdx) in [#1563](https://github.com/jdx/hk/pull/1563)
- **(cli)** keep generated output exit codes on closed pipes by [@jdx](https://github.com/jdx) in [#1540](https://github.com/jdx/hk/pull/1540)
- **(cli)** print failures once, without Rust locations or a bogus fix hint by [@jdx](https://github.com/jdx) in [#1588](https://github.com/jdx/hk/pull/1588)
- **(config)** union user skip_steps, skip_hooks and hide_warnings with the project's, and warn when hk.local.pkl replaces hk.pkl by [@jdx](https://github.com/jdx) in [#1596](https://github.com/jdx/hk/pull/1596)
- **(config)** honor top-level jobs, accept documented HK_STASH values, and fix the hk config crash by [@jdx](https://github.com/jdx) in [#1594](https://github.com/jdx/hk/pull/1594)
- **(config)** honor subproject skip_steps and warn about ignored subproject settings by [@jdx](https://github.com/jdx) in [#1615](https://github.com/jdx/hk/pull/1615)
- **(docs)** stop sidebar links showing through the logo when it bounces by [@jdx](https://github.com/jdx) in [#1554](https://github.com/jdx/hk/pull/1554)
- **(git)** skip tracked files with non-UTF-8 names with a warning in --all, --glob, --from-ref and file arguments by [@jdx](https://github.com/jdx) in [#1613](https://github.com/jdx/hk/pull/1613)
- **(init)** explain why a hook is missing and print next steps after hk init by [@jdx](https://github.com/jdx) in [#1564](https://github.com/jdx/hk/pull/1564)
- **(install)** correct the --force-local message when a global install exists by [@jdx](https://github.com/jdx) in [#1616](https://github.com/jdx/hk/pull/1616)
- **(install)** keep hook commands working after hk upgrades and under a minimal PATH by [@jdx](https://github.com/jdx) in [#1597](https://github.com/jdx/hk/pull/1597)
- **(mcp)** make cancel_run stop the real hk run instead of sticking in cancelling by [@jdx](https://github.com/jdx) in [#1607](https://github.com/jdx/hk/pull/1607)
- **(mcp)** cap step output in structured results and report pre-run failures by [@jdx](https://github.com/jdx) in [#1605](https://github.com/jdx/hk/pull/1605)
- **(mcp)** include untracked and binary files in get_diff and surface capture errors by [@jdx](https://github.com/jdx) in [#1601](https://github.com/jdx/hk/pull/1601)
- **(pkl)** load configs that amend the v1 package schema by [@jdx](https://github.com/jdx) in [#1560](https://github.com/jdx/hk/pull/1560)
- **(pkl)** hide mirror credentials in failed package download errors by [@jdx](https://github.com/jdx) in [#1620](https://github.com/jdx/hk/pull/1620)
- **(pkl)** show file, line and column for Pkl syntax errors, including in imported files by [@jdx](https://github.com/jdx) in [#1598](https://github.com/jdx/hk/pull/1598)
- **(stash)** preserve CRLF when restoring unstaged files by [@jdx](https://github.com/jdx) in [#1535](https://github.com/jdx/hk/pull/1535)
- **(stash)** restore unstaged text over a staged binary file no step changed by [@jdx](https://github.com/jdx) in [#1580](https://github.com/jdx/hk/pull/1580)
- **(stash)** stash tracked files whose names start with a colon by [@jdx](https://github.com/jdx) in [#1614](https://github.com/jdx/hk/pull/1614)
- **(stash)** keep a staged edit when its worktree copy was reverted to HEAD by [@jdx](https://github.com/jdx) in [#1602](https://github.com/jdx/hk/pull/1602)
- **(stash)** keep a merge or cherry-pick in progress when stashing the worktree by [@jdx](https://github.com/jdx) in [#1609](https://github.com/jdx/hk/pull/1609)
- **(stash)** restore hk's own stash entry by commit id so concurrent stashes are never touched by [@jdx](https://github.com/jdx) in [#1637](https://github.com/jdx/hk/pull/1637)
- **(stash)** serialize stash and restore across hk processes and linked worktrees by [@jdx](https://github.com/jdx) in [#1636](https://github.com/jdx/hk/pull/1636)
- **(stash)** restore stashed changes when hk is terminated and recover them after a crash by [@jdx](https://github.com/jdx) in [#1641](https://github.com/jdx/hk/pull/1641)
- **(step)** isolate formatter patches from concurrent commands and staging by [@nettlesh](https://github.com/nettlesh) in [#1392](https://github.com/jdx/hk/pull/1392)
- **(step)** keep interactive steps in hk's process group by [@jdx](https://github.com/jdx) in [#1557](https://github.com/jdx/hk/pull/1557)
- **(step)** say "command not found" when an argv step's tool is not installed by [@jdx](https://github.com/jdx) in [#1579](https://github.com/jdx/hk/pull/1579)
- **(step)** add exec_ok for condition shell tests and stop exec panicking by [@jdx](https://github.com/jdx) in [#1610](https://github.com/jdx/hk/pull/1610)
- **(step)** run steps that depend on a step with no files instead of hanging by [@jdx](https://github.com/jdx) in [#1584](https://github.com/jdx/hk/pull/1584)
- **(step)** select files in directories whose names contain brackets or braces by [@jdx](https://github.com/jdx) in [#1592](https://github.com/jdx/hk/pull/1592)
- **(step)** keep percent signs in file names literal under cmd.exe by [@jdx](https://github.com/jdx) in [#1568](https://github.com/jdx/hk/pull/1568)
- **(step)** end tools left running by a fail-fast cancel on Windows by [@jdx](https://github.com/jdx) in [#1625](https://github.com/jdx/hk/pull/1625)
- **(step)** exclude a directory's files when a step or group exclude names it by [@jdx](https://github.com/jdx) in [#1606](https://github.com/jdx/hk/pull/1606)
- **(step)** report diagnostic paths relative to the repository root for steps that run in a subdirectory by [@jdx](https://github.com/jdx) in [#1638](https://github.com/jdx/hk/pull/1638)
- **(step)** run a custom shell directly on Windows and accept a quoted shell path by [@jdx](https://github.com/jdx) in [#1628](https://github.com/jdx/hk/pull/1628)
- **(step)** batch Windows cmd shims below the cmd.exe line limit by [@jdx](https://github.com/jdx) in [#1618](https://github.com/jdx/hk/pull/1618)
- **(step)** type scripts whose env shebang has -S, options or variables by [@jdx](https://github.com/jdx) in [#1611](https://github.com/jdx/hk/pull/1611)
- **(step)** keep diagnostics from every started job when another job fails by [@jdx](https://github.com/jdx) in [#1642](https://github.com/jdx/hk/pull/1642)
- **(step)** report steps stopped by Ctrl-C as cancelled instead of failed by [@jdx](https://github.com/jdx) in [#1643](https://github.com/jdx/hk/pull/1643)
- **(util)** check files whose 8 KiB probe splits a multibyte char and keys in non-UTF-8 files by [@jdx](https://github.com/jdx) in [#1572](https://github.com/jdx/hk/pull/1572)
- **(util)** accept git-generated merge and revert titles in check-conventional-commit by [@jdx](https://github.com/jdx) in [#1566](https://github.com/jdx/hk/pull/1566)
- **(util)** check protected branch, exec bits and case conflicts against git's own state by [@jdx](https://github.com/jdx) in [#1577](https://github.com/jdx/hk/pull/1577)
- **(util)** keep non-UTF-8 files and symlinks intact in fix-smart-quotes by [@jdx](https://github.com/jdx) in [#1570](https://github.com/jdx/hk/pull/1570)
- **(validate)** reject dependency cycles, self-dependencies and invalid step globs at load time by [@jdx](https://github.com/jdx) in [#1567](https://github.com/jdx/hk/pull/1567)

### 📚 Documentation

- **(builtins)** show file selectors, script commands and options in the catalogue by [@jdx](https://github.com/jdx) in [#1562](https://github.com/jdx/hk/pull/1562)
- **(config)** explain where diagnostics come from and when a step needs diagnostic_format by [@jdx](https://github.com/jdx) in [#1619](https://github.com/jdx/hk/pull/1619)
- **(config)** document sharing one configuration across repositories by [@jdx](https://github.com/jdx) in [#1591](https://github.com/jdx/hk/pull/1591)
- **(settings)** describe pkl rewrite and CA variables for the built-in evaluator by [@jdx](https://github.com/jdx) in [#1617](https://github.com/jdx/hk/pull/1617)
- refresh competitor benchmark for v2.4.0 by [@jdx](https://github.com/jdx) in [#1536](https://github.com/jdx/hk/pull/1536)
- replace the sea shanty with Bound for the Main and its music video by [@jdx](https://github.com/jdx) in [#1541](https://github.com/jdx/hk/pull/1541)
- take the new shanty video down if its poster cannot be published by [@jdx](https://github.com/jdx) in [#1543](https://github.com/jdx/hk/pull/1543)
- add a sea shanty mode to the landing page by [@jdx](https://github.com/jdx) in [#1544](https://github.com/jdx/hk/pull/1544)
- keep a link to the sea shanty when scripting is off by [@jdx](https://github.com/jdx) in [#1545](https://github.com/jdx/hk/pull/1545)
- generate the pirate CLI reference from the English one by [@jdx](https://github.com/jdx) in [#1550](https://github.com/jdx/hk/pull/1550)
- restrict AI replies on Discussions and Issues and note the instant ban by [@jdx](https://github.com/jdx) in [#1559](https://github.com/jdx/hk/pull/1559)
- start getting started with a first configuration that needs no linters by [@jdx](https://github.com/jdx) in [#1561](https://github.com/jdx/hk/pull/1561)
- correct stash, type-checker lock, and patch-apply descriptions by [@jdx](https://github.com/jdx) in [#1578](https://github.com/jdx/hk/pull/1578)
- add lefthook and husky with lint-staged migration guides by [@jdx](https://github.com/jdx) in [#1589](https://github.com/jdx/hk/pull/1589)

### ⚡ Performance

- **(config)** evaluate only the builtins a config uses, cutting cold load from ~1.4 s to ~0.07 s by [@jdx](https://github.com/jdx) in [#1581](https://github.com/jdx/hk/pull/1581)
- **(git)** skip the untracked scan for runs that name their files, e.g. hk check FILE by [@jdx](https://github.com/jdx) in [#1587](https://github.com/jdx/hk/pull/1587)
- **(stash)** restore unstaged files no step changed with one git process by [@jdx](https://github.com/jdx) in [#1612](https://github.com/jdx/hk/pull/1612)
- **(stash)** stop rescanning the worktree before stashing, saving ~80 ms on large repos by [@jdx](https://github.com/jdx) in [#1595](https://github.com/jdx/hk/pull/1595)
- **(step)** resolve workspace_indicator once per directory, saving ~120 ms per step in large monorepos by [@jdx](https://github.com/jdx) in [#1599](https://github.com/jdx/hk/pull/1599)
- **(step)** run read-only check-only steps side by side in fix hooks by [@jdx](https://github.com/jdx) in [#1586](https://github.com/jdx/hk/pull/1586)
- use mimalloc as the global allocator by [@jdx](https://github.com/jdx) in [#1635](https://github.com/jdx/hk/pull/1635)
- bump pklr to 4.0.0 (hk validate 14x faster) by [@jdx](https://github.com/jdx) in [#1644](https://github.com/jdx/hk/pull/1644)

### 🧪 Testing

- **(windows)** run every e2e-win case and cover fix, staging and installed hooks by [@jdx](https://github.com/jdx) in [#1574](https://github.com/jdx/hk/pull/1574)
- fix bats teardown and event-order flakes and surface CI retries by [@jdx](https://github.com/jdx) in [#1583](https://github.com/jdx/hk/pull/1583)

### 🛡️ Security

- **(deps)** update dependency esbuild to ^0.28.0 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1548](https://github.com/jdx/hk/pull/1548)
- **(step)** refuse check_diff patches that write inside .git by [@jdx](https://github.com/jdx) in [#1585](https://github.com/jdx/hk/pull/1585)
- point the landing page at the sea shanty by [@jdx](https://github.com/jdx) in [#1542](https://github.com/jdx/hk/pull/1542)
- turn sea shanty mode into a pirate edition of the whole docs site by [@jdx](https://github.com/jdx) in [#1549](https://github.com/jdx/hk/pull/1549)
- document what hk executes, global hook reach, and --safe limits in a security model page by [@jdx](https://github.com/jdx) in [#1575](https://github.com/jdx/hk/pull/1575)
- bring the sea shanty contributing page up to date with the English page by [@jdx](https://github.com/jdx) in [#1631](https://github.com/jdx/hk/pull/1631)

### 🔍 Other Changes

- **(benchmark)** gate hook stashing and cold config loads in the perf check by [@jdx](https://github.com/jdx) in [#1608](https://github.com/jdx/hk/pull/1608)
- **(entire)** store checkpoints in a private repository by [@jdx](https://github.com/jdx) in [74bd981](https://github.com/jdx/hk/commit/74bd981576eaacfd3f6b2031c67dad010b9abf2f)
- **(entire)** commit codex session hooks by [@jdx](https://github.com/jdx) in [71966d2](https://github.com/jdx/hk/commit/71966d24e7c4511202c49c6c83ea91dcf094ab47)
- **(entire)** commit claude session hooks by [@jdx](https://github.com/jdx) in [2298ebf](https://github.com/jdx/hk/commit/2298ebffd5703052c3cc5217709acbe7a2e271e9)
- **(entire)** store checkpoints in a private repository by [@jdx](https://github.com/jdx) in [4a4e806](https://github.com/jdx/hk/commit/4a4e806dcce8e70d0dc57eb93a835be77127f6c1)
- **(entire)** restore lower-cost trail findings by [@jdx](https://github.com/jdx) in [6eed674](https://github.com/jdx/hk/commit/6eed67436665fc957f35fde560fb02e5af94a3da)
- **(install)** refuse legacy hook installs that overwrite foreign hooks or symlinks by [@jdx](https://github.com/jdx) in [#1593](https://github.com/jdx/hk/pull/1593)
- **(release)** smoke-run every release archive before the release is created by [@jdx](https://github.com/jdx) in [#1565](https://github.com/jdx/hk/pull/1565)
- **(security)** check RustSec advisories in CI and document gh release verify by [@jdx](https://github.com/jdx) in [#1569](https://github.com/jdx/hk/pull/1569)
- unblock the docs deploy and stop re-rendering unchanged videos by [@jdx](https://github.com/jdx) in [#1551](https://github.com/jdx/hk/pull/1551)
- limit each contributor to one open draft PR by [@jdx](https://github.com/jdx) in [#1555](https://github.com/jdx/hk/pull/1555)
- lint test code by running clippy with --all-targets by [@jdx](https://github.com/jdx) in [#1582](https://github.com/jdx/hk/pull/1582)
- combine hosted Bats configurations by [@jdx](https://github.com/jdx) in [#1633](https://github.com/jdx/hk/pull/1633)
- skip full checks for docs-only pull requests by [@jdx](https://github.com/jdx) in [#1634](https://github.com/jdx/hk/pull/1634)
- remove redundant package.homepage from Cargo.toml by [@jdx](https://github.com/jdx) in [#1639](https://github.com/jdx/hk/pull/1639)

### 📦️ Dependency Updates

- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1537](https://github.com/jdx/hk/pull/1537)
- update jdx crates by [@renovate[bot]](https://github.com/renovate[bot]) in [#1539](https://github.com/jdx/hk/pull/1539)
- update github actions by [@renovate[bot]](https://github.com/renovate[bot]) in [#1546](https://github.com/jdx/hk/pull/1546)
- update dependency aube to latest by [@renovate[bot]](https://github.com/renovate[bot]) in [#1547](https://github.com/jdx/hk/pull/1547)
- update dependency communique to latest by [@renovate[bot]](https://github.com/renovate[bot]) in [#1553](https://github.com/jdx/hk/pull/1553)
- update rust crate clx to v3.0.3 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1552](https://github.com/jdx/hk/pull/1552)
- update dependency aube to latest by [@renovate[bot]](https://github.com/renovate[bot]) in [#1556](https://github.com/jdx/hk/pull/1556)

## [2.4.0](https://github.com/jdx/hk/compare/v2.3.1..v2.4.0) - 2026-09-28

### 🚀 Features

- **(builtins)** apply pinact's fixes as a patch with new hk util sarif-diff by [@jdx](https://github.com/jdx) in [#1515](https://github.com/jdx/hk/pull/1515)
- **(builtins)** give seven formatters a check_diff with new hk util format-diff by [@jdx](https://github.com/jdx) in [#1514](https://github.com/jdx/hk/pull/1514)
- **(builtins)** add check_diff to ruff, oxfmt, shellharden, and go_lines by [@jdx](https://github.com/jdx) in [#1516](https://github.com/jdx/hk/pull/1516)
- **(step)** warn when a check_diff patch doesn't apply by [@jdx](https://github.com/jdx) in [#1517](https://github.com/jdx/hk/pull/1517)
- **(step)** apply check_diff patches in hk instead of running git apply by [@jdx](https://github.com/jdx) in [#1520](https://github.com/jdx/hk/pull/1520)
- **(test)** add "diff" step tests that require check_diff patches to apply by [@jdx](https://github.com/jdx) in [#1518](https://github.com/jdx/hk/pull/1518)

### 🐛 Bug Fixes

- **(builtins)** run selene and zizmor once in fix mode by [@jdx](https://github.com/jdx) in [#1511](https://github.com/jdx/hk/pull/1511)
- **(builtins)** let go_lines take an argv prefix by [@jdx](https://github.com/jdx) in [#1523](https://github.com/jdx/hk/pull/1523)
- **(install)** make concurrent local installs reliable by [@jdx](https://github.com/jdx) in [#1533](https://github.com/jdx/hk/pull/1533)
- **(step)** apply go mod tidy and isort diffs and keep carriage returns in patches by [@jdx](https://github.com/jdx) in [#1513](https://github.com/jdx/hk/pull/1513)
- **(step)** stop finished check_diff jobs leaving a spinner on screen by [@jdx](https://github.com/jdx) in [#1530](https://github.com/jdx/hk/pull/1530)
- **(step)** stage files created by check_diff patches by [@jdx](https://github.com/jdx) in [#1524](https://github.com/jdx/hk/pull/1524)

### 📚 Documentation

- refresh competitor benchmark for v2.3.0 by [@jdx](https://github.com/jdx) in [#1498](https://github.com/jdx/hk/pull/1498)
- refresh competitor benchmark for v2.3.1 by [@jdx](https://github.com/jdx) in [#1509](https://github.com/jdx/hk/pull/1509)
- make the docs site favicon transparent and theme-aware by [@jdx](https://github.com/jdx) in [#1510](https://github.com/jdx/hk/pull/1510)
- show fixers sharing files under read locks in the showreel by [@jdx](https://github.com/jdx) in [#1532](https://github.com/jdx/hk/pull/1532)

### ⚡ Performance

- **(builtins)** apply trailing_whitespace and newlines diffs instead of rerunning them by [@jdx](https://github.com/jdx) in [#1528](https://github.com/jdx/hk/pull/1528)
- **(fix)** run read-only check_diff steps in parallel with steps that read the same files by [@jdx](https://github.com/jdx) in [#1519](https://github.com/jdx/hk/pull/1519)

### 🧪 Testing

- **(builtins)** test rumdl builtins against rumdl 0.2.77 by [@jdx](https://github.com/jdx) in [#1512](https://github.com/jdx/hk/pull/1512)

### 🔍 Other Changes

- **(benchmark)** stop refresh pushes failing when main changes a workflow by [@jdx](https://github.com/jdx) in [#1508](https://github.com/jdx/hk/pull/1508)
- **(benchmark)** add unused imports so ruff check has defects to fix by [@jdx](https://github.com/jdx) in [#1529](https://github.com/jdx/hk/pull/1529)
- allow more time for hosted macOS Bats tests by [@jdx](https://github.com/jdx) in [4eae400](https://github.com/jdx/hk/commit/4eae4006f2705c336e779bf37fa913807cdcad78)
- cache mise tools across CI jobs by [@jdx](https://github.com/jdx) in [#1526](https://github.com/jdx/hk/pull/1526)
- restore Bats mise tools on every runner by [@jdx](https://github.com/jdx) in [#1527](https://github.com/jdx/hk/pull/1527)

### 📦️ Dependency Updates

- update jdx/packslip action to v1.4.0 by [@jdx](https://github.com/jdx) in [#1507](https://github.com/jdx/hk/pull/1507)
- update rust crate ensembler to v1.1.4 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1497](https://github.com/jdx/hk/pull/1497)
- update rust crate ensembler to v1.1.5 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1521](https://github.com/jdx/hk/pull/1521)
- bump mbx to 1.19.0 by [@jdx](https://github.com/jdx) in [#1525](https://github.com/jdx/hk/pull/1525)

## [2.3.1](https://github.com/jdx/hk/compare/v2.3.0..v2.3.1) - 2026-09-27

### 🐛 Bug Fixes

- **(config)** load amended steps whose tests use a local named like a StepTest property by [@jdx](https://github.com/jdx) in [#1490](https://github.com/jdx/hk/pull/1490)
- **(stage)** run pre-commit fixers again in repositories with a split index by [@jdx](https://github.com/jdx) in [#1491](https://github.com/jdx/hk/pull/1491)
- **(stash)** stop losing untracked and unstaged files when a filename is not valid UTF-8 by [@jdx](https://github.com/jdx) in [#1488](https://github.com/jdx/hk/pull/1488)
- **(stash)** run hooks when the worktree has intent-to-add files by [@jdx](https://github.com/jdx) in [#1492](https://github.com/jdx/hk/pull/1492)
- **(stash)** hide untracked files from steps when tracked files have unstaged changes by [@jdx](https://github.com/jdx) in [#1501](https://github.com/jdx/hk/pull/1501)

### 📚 Documentation

- refresh competitor benchmark for v2.3.0 by [@jdx](https://github.com/jdx) in [#1480](https://github.com/jdx/hk/pull/1480)
- make the landing-page example config define the fix hook by [@jdx](https://github.com/jdx) in [#1479](https://github.com/jdx/hk/pull/1479)
- add a one-minute showreel to the landing page by [@jdx](https://github.com/jdx) in [#1478](https://github.com/jdx/hk/pull/1478)

### ⚡ Performance

- **(builtins)** speed up trailing_whitespace and newlines by fixing files directly and scanning in parallel by [@jdx](https://github.com/jdx) in [#1495](https://github.com/jdx/hk/pull/1495)
- **(builtins)** check formatted JSON and YAML files without running jq or yq on each one by [@jdx](https://github.com/jdx) in [#1489](https://github.com/jdx/hk/pull/1489)
- **(hook)** read git status about 10 ms faster when a hook starts by [@jdx](https://github.com/jdx) in [#1484](https://github.com/jdx/hk/pull/1484)
- **(lock)** stop fixers waiting behind jobs that share none of their files by [@jdx](https://github.com/jdx) in [#1503](https://github.com/jdx/hk/pull/1503)
- **(release)** start hk about 0.8 ms faster on Linux by linking non-PIE by [@jdx](https://github.com/jdx) in [#1482](https://github.com/jdx/hk/pull/1482)
- **(stage)** stop hashing the whole git index before each step stages its fixes by [@jdx](https://github.com/jdx) in [#1486](https://github.com/jdx/hk/pull/1486)
- **(step)** stage fixes from steps that finish together with one git add by [@jdx](https://github.com/jdx) in [#1485](https://github.com/jdx/hk/pull/1485)
- **(step)** parse check_diff output for large jobs without canonicalizing every file by [@jdx](https://github.com/jdx) in [#1487](https://github.com/jdx/hk/pull/1487)
- **(step)** start the first linter sooner on large repos by cutting hk's per-file work by [@jdx](https://github.com/jdx) in [#1494](https://github.com/jdx/hk/pull/1494)
- **(step)** make batched steps share --jobs instead of each starting --jobs processes by [@jdx](https://github.com/jdx) in [#1496](https://github.com/jdx/hk/pull/1496)

### 🧪 Testing

- **(builtins)** give the jq and yq batch test enough jobs for two batches per step by [@jdx](https://github.com/jdx) in [#1500](https://github.com/jdx/hk/pull/1500)
- **(builtins)** run jq builtin tests against the pinned jq 1.8.1 by [@jdx](https://github.com/jdx) in [#1499](https://github.com/jdx/hk/pull/1499)
- run backend-independent builtin tests only in the nolibgit2 suite by [@jdx](https://github.com/jdx) in [#1505](https://github.com/jdx/hk/pull/1505)

### 🛡️ Security

- **(config)** start every hk command about 30 ms sooner by reading cache files in one call by [@jdx](https://github.com/jdx) in [#1483](https://github.com/jdx/hk/pull/1483)

### 🔍 Other Changes

- **(benchmark)** add a small-commit scenario and type checkers to the competitor benchmark by [@jdx](https://github.com/jdx) in [#1493](https://github.com/jdx/hk/pull/1493)

### 📦️ Dependency Updates

- require Rust 1.94 to build hk by [@jdx](https://github.com/jdx) in [#1502](https://github.com/jdx/hk/pull/1502)
- update mbx to 1.18.0 and mr-boxington-action to v1.5.0 by [@jdx](https://github.com/jdx) in [#1504](https://github.com/jdx/hk/pull/1504)

## [2.3.0](https://github.com/jdx/hk/compare/v2.2.0..v2.3.0) - 2026-09-26

### 🚀 Features

- **(config)** add batch_min_files to set the fewest files per batch by [@jdx](https://github.com/jdx) in [#1475](https://github.com/jdx/hk/pull/1475)

### 🐛 Bug Fixes

- **(builtins)** apply jq and yq check_diff patches instead of rerunning the tool by [@jdx](https://github.com/jdx) in [#1468](https://github.com/jdx/hk/pull/1468)
- **(stash)** skip stashing before the first commit with the git CLI backend by [@jdx](https://github.com/jdx) in [#1469](https://github.com/jdx/hk/pull/1469)
- **(step)** stop git from crashing with SIGBUS while another step rewrites a file by [@jdx](https://github.com/jdx) in [#1476](https://github.com/jdx/hk/pull/1476)

### 📚 Documentation

- **(benchmarks)** compare only configurations that are safe by design by [@jdx](https://github.com/jdx) in [#1465](https://github.com/jdx/hk/pull/1465)
- **(benchmarks)** lead with results and simplify the method on the benchmarks page by [@jdx](https://github.com/jdx) in [#1472](https://github.com/jdx/hk/pull/1472)
- refresh competitor benchmark for v2.2.0 by [@jdx](https://github.com/jdx) in [#1462](https://github.com/jdx/hk/pull/1462)

### ⚡ Performance

- **(release)** PGO-optimize the x86_64 musl and macOS arm64 binaries by [@jdx](https://github.com/jdx) in [#1470](https://github.com/jdx/hk/pull/1470)
- **(step)** stage each fixer's files as soon as it finishes by [@jdx](https://github.com/jdx) in [#1466](https://github.com/jdx/hk/pull/1466)
- **(step)** release a job slot while waiting for another step's files by [@jdx](https://github.com/jdx) in [#1473](https://github.com/jdx/hk/pull/1473)

### 🛡️ Security

- **(benchmark)** show each scenario's mode on the benchmarks page by [@jdx](https://github.com/jdx) in [#1467](https://github.com/jdx/hk/pull/1467)

### 🔍 Other Changes

- **(benchmark)** run competitors' whitespace fixers from pre-commit-hooks and isolate black's cache by [@jdx](https://github.com/jdx) in [#1463](https://github.com/jdx/hk/pull/1463)
- **(benchmark)** measure hk's yq builtin as shipped by [@jdx](https://github.com/jdx) in [#1474](https://github.com/jdx/hk/pull/1474)
- accept pull request titles whose description starts with an acronym by [@jdx](https://github.com/jdx) in [32f72df](https://github.com/jdx/hk/commit/32f72df4f82bc8e39c76603b24bdb863aba8808c)

### 📦️ Dependency Updates

- update rust crate demand to v2.3.0 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1477](https://github.com/jdx/hk/pull/1477)

## [2.2.0](https://github.com/jdx/hk/compare/v2.1.0..v2.2.0) - 2026-09-25

### 🚀 Features

- **(builtins)** track `[.]rustfmt.toml` for `cargo-fmt` by [@sanga](https://github.com/sanga) in [#1446](https://github.com/jdx/hk/pull/1446)
- **(builtins)** add renovate-deps checker by [@zeitlinger](https://github.com/zeitlinger) in [#1448](https://github.com/jdx/hk/pull/1448)
- **(builtins)** add lychee-extended checker by [@zeitlinger](https://github.com/zeitlinger) in [#1449](https://github.com/jdx/hk/pull/1449)
- **(check)** add `--junit-xml` report of per-step results by [@sanga](https://github.com/sanga) in [#1432](https://github.com/jdx/hk/pull/1432)
- **(hook)** expose git hook arguments to condition expressions by [@jdx](https://github.com/jdx) in [#1445](https://github.com/jdx/hk/pull/1445)
- **(init)** discover nested source files with ignore rules by [@zeitlinger](https://github.com/zeitlinger) in [#1403](https://github.com/jdx/hk/pull/1403)
- **(migrate)** run unconverted pre-commit hooks through prek or pre-commit by [@jdx](https://github.com/jdx) in [#1459](https://github.com/jdx/hk/pull/1459)
- **(step)** add svelte, vue, and astro file types by [@nettlesh](https://github.com/nettlesh) in [#1428](https://github.com/jdx/hk/pull/1428)

### 🐛 Bug Fixes

- **(builtins)** fix each file separately in yq builtin by [@jdx](https://github.com/jdx) in [#1452](https://github.com/jdx/hk/pull/1452)
- **(config)** key config cache on env vars read by pkl by [@christopher-buss](https://github.com/christopher-buss) in [#1450](https://github.com/jdx/hk/pull/1450)
- **(config)** accept a Regex for the top-level exclude setting by [@jdx](https://github.com/jdx) in [#1460](https://github.com/jdx/hk/pull/1460)
- **(hook)** stop staging files that another step is still fixing by [@jdx](https://github.com/jdx) in [#1453](https://github.com/jdx/hk/pull/1453)
- **(init)** preserve existing mise configuration by [@zeitlinger](https://github.com/zeitlinger) in [#1404](https://github.com/jdx/hk/pull/1404)
- **(init)** detect native biome and eslint configuration by [@zeitlinger](https://github.com/zeitlinger) in [#1402](https://github.com/jdx/hk/pull/1402)
- **(step)** classify HTML-like templates and XML content as text by [@nettlesh](https://github.com/nettlesh) in [#1427](https://github.com/jdx/hk/pull/1427)
- exit like SIGPIPE instead of aborting when output's reader closes by [@jdx](https://github.com/jdx) in [#1442](https://github.com/jdx/hk/pull/1442)

### 📚 Documentation

- explain git hooks and parallel checks plainly by [@jdx](https://github.com/jdx) in [#1437](https://github.com/jdx/hk/pull/1437)

### ⚡ Performance

- **(builtins)** keep black's cache and batch jq and yq by [@jdx](https://github.com/jdx) in [#1454](https://github.com/jdx/hk/pull/1454)
- **(step)** batch at least 4 files per process by [@jdx](https://github.com/jdx) in [#1458](https://github.com/jdx/hk/pull/1458)
- **(step)** fix directly unless a step opts into check_first by [@jdx](https://github.com/jdx) in [#1461](https://github.com/jdx/hk/pull/1461)

### 🛡️ Security

- remove Entire trail runners by [@jdx](https://github.com/jdx) in [#1443](https://github.com/jdx/hk/pull/1443)

### 🔍 Other Changes

- **(benchmark)** compare hk with lefthook, pre-commit and prek on speed and correct output by [@jdx](https://github.com/jdx) in [#1455](https://github.com/jdx/hk/pull/1455)
- float jdx tools and aube on latest without a release-age delay by [@jdx](https://github.com/jdx) in [#1444](https://github.com/jdx/hk/pull/1444)

### 📦️ Dependency Updates

- update jdx/packslip action to v1.2.0 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1420](https://github.com/jdx/hk/pull/1420)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1411](https://github.com/jdx/hk/pull/1411)
- update namespacelabs/nscloud-cache-action action to v1.7.0 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1424](https://github.com/jdx/hk/pull/1424)
- update dependency aube to latest by [@renovate[bot]](https://github.com/renovate[bot]) in [#1429](https://github.com/jdx/hk/pull/1429)
- repair hk after lockfile maintenance and update mr-boxington-action to v1.4.0 by [@jdx](https://github.com/jdx) in [#1433](https://github.com/jdx/hk/pull/1433)
- bump jdx/renovate-config workflows to c736149 by [@jdx](https://github.com/jdx) in [2c3e7e3](https://github.com/jdx/hk/commit/2c3e7e3ab89eb91fb9ec2d7ebf6818558eb9a0ad)
- bump jdx/renovate-config workflows to aa49efc by [@jdx](https://github.com/jdx) in [e653613](https://github.com/jdx/hk/commit/e65361306cb49846737f620b9864bb870b94b9e9)
- update rust crate usage-rs to v6.11.1 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1438](https://github.com/jdx/hk/pull/1438)
- bump jdx/renovate-config workflows to 5b46432 by [@jdx](https://github.com/jdx) in [07cf695](https://github.com/jdx/hk/commit/07cf6953a761a2addc94b92c5f8307240a1ab9df)
- pin jdx/renovate-config workflows to v1.0.0 by [@jdx](https://github.com/jdx) in [9352ba3](https://github.com/jdx/hk/commit/9352ba33f0c792397ad34564f658e7721ef0f08f)
- update communique to 1.4.2 in mise.lock by [@jdx](https://github.com/jdx) in [b76d087](https://github.com/jdx/hk/commit/b76d0876a4553cc7e0492da7b8b01e31b72f211c)
- update rust crate demand to v2.2.0 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1457](https://github.com/jdx/hk/pull/1457)

### New Contributors

- @christopher-buss made their first contribution in [#1450](https://github.com/jdx/hk/pull/1450)
- @sanga made their first contribution in [#1446](https://github.com/jdx/hk/pull/1446)

## [2.1.0](https://github.com/jdx/hk/compare/v2.0.1..v2.1.0) - 2026-09-23

### 🚀 Features

- **(builtins)** add kube-linter for plain Kubernetes manifests by [@zeitlinger](https://github.com/zeitlinger) in [#1394](https://github.com/jdx/hk/pull/1394)
- **(builtins)** add fix for editorconfig-checker by [@lucacome](https://github.com/lucacome) in [#1397](https://github.com/jdx/hk/pull/1397)
- **(builtins)** add dotnet formatting for C# and Visual Basic by [@zeitlinger](https://github.com/zeitlinger) in [#1393](https://github.com/jdx/hk/pull/1393)
- **(pkl)** support glob imports in hk configuration by [@jdx](https://github.com/jdx) in [#1423](https://github.com/jdx/hk/pull/1423)

### 🐛 Bug Fixes

- **(builtins)** preserve typos errors with custom shells by [@zeitlinger](https://github.com/zeitlinger) in [#1398](https://github.com/jdx/hk/pull/1398)
- **(config)** pick up pkl import changes that hk's config cache used to miss by [@jdx](https://github.com/jdx) in [#1422](https://github.com/jdx/hk/pull/1422)
- **(pre-push)** warn instead of crashing on malformed lines from stdin by [@connormharris](https://github.com/connormharris) in [#1352](https://github.com/jdx/hk/pull/1352)

### 🧪 Testing

- **(bats)** preinstall builtin tool stubs to stop spurious symlink failures by [@jdx](https://github.com/jdx) in [#1396](https://github.com/jdx/hk/pull/1396)

### 🛡️ Security

- add entire trail runners by [@jdx](https://github.com/jdx) in [#1399](https://github.com/jdx/hk/pull/1399)

### 🔍 Other Changes

- **(ci)** comment on a discussion when the PR implementing it merges by [@jdx](https://github.com/jdx) in [#1413](https://github.com/jdx/hk/pull/1413)
- re-pin aube-lock reusable workflow to current renovate-config main by [@jdx](https://github.com/jdx) in [#1388](https://github.com/jdx/hk/pull/1388)
- regenerate mise.lock on renovate branches so tool bumps stop failing every job by [@jdx](https://github.com/jdx) in [#1389](https://github.com/jdx/hk/pull/1389)
- fix macOS bats attempt-1 timeouts and publish builtin test timings by [@jdx](https://github.com/jdx) in [#1395](https://github.com/jdx/hk/pull/1395)
- remove entire and codex agent hooks by [@jdx](https://github.com/jdx) in [b23b605](https://github.com/jdx/hk/commit/b23b6058eae053a06a065e1e37770db3c2971698)
- re-pin renovate-config reusable workflows to current main by [@jdx](https://github.com/jdx) in [#1408](https://github.com/jdx/hk/pull/1408)
- stop compiling cargo-edit and rebuilding hk in every CI job by [@jdx](https://github.com/jdx) in [#1410](https://github.com/jdx/hk/pull/1410)
- re-pin renovate-config reusable workflows to current main by [@jdx](https://github.com/jdx) in [24fe99e](https://github.com/jdx/hk/commit/24fe99ec4627d15d5fab86c4cbb252924565cadc)

### 📦️ Dependency Updates

- update anthropics/claude-code-action action to v1.0.217 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1382](https://github.com/jdx/hk/pull/1382)
- update dependency github:jdx/tak to v0.0.10 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1384](https://github.com/jdx/hk/pull/1384)
- update rust crate dirs to v7 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1386](https://github.com/jdx/hk/pull/1386)
- update dependency @modelcontextprotocol/ext-apps to v2 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1387](https://github.com/jdx/hk/pull/1387)
- update anthropics/claude-code-action action to v1.0.219 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1391](https://github.com/jdx/hk/pull/1391)
- update dependency vitest to v5 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1385](https://github.com/jdx/hk/pull/1385)
- update dependency aube to latest by [@renovate[bot]](https://github.com/renovate[bot]) in [#1383](https://github.com/jdx/hk/pull/1383)
- update rust crate xx to v2.6.2 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1406](https://github.com/jdx/hk/pull/1406)
- update rust crate pklr to v2.0.5 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1407](https://github.com/jdx/hk/pull/1407)
- bump mr-boxington to 1.14.0 and drop the mbx fallback docs by [@jdx](https://github.com/jdx) in [#1409](https://github.com/jdx/hk/pull/1409)
- update zizmorcore/zizmor-action action to v0.6.4 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1419](https://github.com/jdx/hk/pull/1419)
- update anthropics/claude-code-action action to v1.0.225 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1414](https://github.com/jdx/hk/pull/1414)
- update anthropics/claude-code-action action to v1.0.226 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1426](https://github.com/jdx/hk/pull/1426)

### New Contributors

- @connormharris made their first contribution in [#1352](https://github.com/jdx/hk/pull/1352)
- @zeitlinger made their first contribution in [#1398](https://github.com/jdx/hk/pull/1398)
- @lucacome made their first contribution in [#1397](https://github.com/jdx/hk/pull/1397)

## [2.0.1](https://github.com/jdx/hk/compare/v2.0.0..v2.0.1) - 2026-09-15

### 🐛 Bug Fixes

- **(builtins)** catch terragrunt errors in shared HCL includes by [@sassdavid](https://github.com/sassdavid) in [#1371](https://github.com/jdx/hk/pull/1371)
- **(test)** report when a step's filters exclude a test's files by [@sassdavid](https://github.com/sassdavid) in [#1373](https://github.com/jdx/hk/pull/1373)

### 🚜 Refactor

- **(builtins)** keep kubeconform's tests valid when it is customized by [@sassdavid](https://github.com/sassdavid) in [#1372](https://github.com/jdx/hk/pull/1372)

### 📚 Documentation

- **(mise)** recommend global hook installation by [@jdx](https://github.com/jdx) in [#1376](https://github.com/jdx/hk/pull/1376)
- prefer optional top-level steps in v2 examples by [@jdx](https://github.com/jdx) in [#1370](https://github.com/jdx/hk/pull/1370)

### 📦️ Dependency Updates

- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1377](https://github.com/jdx/hk/pull/1377)
- bump pklr to 2.0.3 by [@jdx](https://github.com/jdx) in [#1380](https://github.com/jdx/hk/pull/1380)
- update rust crate pklr to v2.0.4 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1381](https://github.com/jdx/hk/pull/1381)
- bump mbx to 1.11.1 by [@jdx](https://github.com/jdx) in [ce9a22a](https://github.com/jdx/hk/commit/ce9a22aed4400672aee61b249da2d55ccf6d34f5)

## [2.0.0](https://github.com/jdx/hk/compare/v1.58.1..v2.0.0) - 2026-09-13

### 🚀 Features

- **(builtins)** add destroyed_symlinks, forbid_submodules, and shebang checks by [@sassdavid](https://github.com/sassdavid) in [#1360](https://github.com/jdx/hk/pull/1360)
- **(builtins)** add mado linter by [@hituzi-no-sippo](https://github.com/hituzi-no-sippo) in [#1349](https://github.com/jdx/hk/pull/1349)
- **(builtins)** add terragrunt and kubeconform by [@sassdavid](https://github.com/sassdavid) in [#1363](https://github.com/jdx/hk/pull/1363)
- **(builtins)** add terraform_docs and terraform_validate by [@sassdavid](https://github.com/sassdavid) in [#1362](https://github.com/jdx/hk/pull/1362)
- **(config)** **breaking** add shared top-level steps by [@jdx](https://github.com/jdx) in [#1255](https://github.com/jdx/hk/pull/1255)
- **(hook)** **breaking** make staging contextual by [@jdx](https://github.com/jdx) in [#1256](https://github.com/jdx/hk/pull/1256)
- ship hk configuration and debugging skills with packslip by [@jdx](https://github.com/jdx) in [#1337](https://github.com/jdx/hk/pull/1337)

### 🐛 Bug Fixes

- **(builtins)** run tflint in each module directory by [@sassdavid](https://github.com/sassdavid) in [#1361](https://github.com/jdx/hk/pull/1361)
- **(builtins)** make zizmor tests pass with hash pinning by [@nettlesh](https://github.com/nettlesh) in [#1366](https://github.com/jdx/hk/pull/1366)
- **(builtins)** use --format files in rubocop check_list_files by [@andyw8](https://github.com/andyw8) in [#1355](https://github.com/jdx/hk/pull/1355)

### 🚜 Refactor

- **(builtins)** **breaking** use flat configurable steps by [@jdx](https://github.com/jdx) in [#1253](https://github.com/jdx/hk/pull/1253)
- **(config)** **breaking** remove deprecated v1 interfaces by [@jdx](https://github.com/jdx) in [#1257](https://github.com/jdx/hk/pull/1257)

### 📚 Documentation

- overhaul guides and redesign the documentation site by [@jdx](https://github.com/jdx) in [#1340](https://github.com/jdx/hk/pull/1340)
- document escaping literal braces in step commands by [@sassdavid](https://github.com/sassdavid) in [#1359](https://github.com/jdx/hk/pull/1359)
- write PR titles and descriptions for release notes by [@jdx](https://github.com/jdx) in [#1364](https://github.com/jdx/hk/pull/1364)

### 🔍 Other Changes

- **(ci)** use self-repository workflow references by [@jdx](https://github.com/jdx) in [#1353](https://github.com/jdx/hk/pull/1353)
- **(release)** publish native completions in packslip by [@jdx](https://github.com/jdx) in [#1336](https://github.com/jdx/hk/pull/1336)
- remove pr.md stray draft accidentally committed in #997 by [@sahidvelji](https://github.com/sahidvelji) in [#1341](https://github.com/jdx/hk/pull/1341)
- cache perf source downloads and install only benchmark tools by [@jdx](https://github.com/jdx) in [#1343](https://github.com/jdx/hk/pull/1343)
- clarify matrix job names by [@jdx](https://github.com/jdx) in [#1368](https://github.com/jdx/hk/pull/1368)

### 📦️ Dependency Updates

- bump mr-boxington to 1.8.3 by [@jdx](https://github.com/jdx) in [#1339](https://github.com/jdx/hk/pull/1339)
- bump mbx to 1.9.0 for performance builds by [@jdx](https://github.com/jdx) in [#1342](https://github.com/jdx/hk/pull/1342)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1345](https://github.com/jdx/hk/pull/1345)
- update zizmorcore/zizmor-action action to v0.6.3 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1347](https://github.com/jdx/hk/pull/1347)
- update anthropics/claude-code-action action to v1.0.211 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1346](https://github.com/jdx/hk/pull/1346)
- update jdx/renovate-config digest to 8cabc2e by [@renovate[bot]](https://github.com/renovate[bot]) in [#1348](https://github.com/jdx/hk/pull/1348)
- update anthropics/claude-code-action action to v1.0.213 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1350](https://github.com/jdx/hk/pull/1350)
- update communique to v1.4.0 by [@jdx](https://github.com/jdx) in [#1365](https://github.com/jdx/hk/pull/1365)

### New Contributors

- @sassdavid made their first contribution in [#1362](https://github.com/jdx/hk/pull/1362)
- @nettlesh made their first contribution in [#1366](https://github.com/jdx/hk/pull/1366)

## [1.58.1](https://github.com/jdx/hk/compare/v1.58.0..v1.58.1) - 2026-09-05

### 📚 Documentation

- generate page-specific social preview images by [@jdx](https://github.com/jdx) in [#1333](https://github.com/jdx/hk/pull/1333)

### 🔍 Other Changes

- **(ci)** bump packslip to v1.1.1 by [@jdx](https://github.com/jdx) in [#1335](https://github.com/jdx/hk/pull/1335)

## [1.58.0](https://github.com/jdx/hk/compare/v1.57.0..v1.58.0) - 2026-09-05

### 🚀 Features

- **(builtins)** add droast dockerfile linter by [@illesnagy1](https://github.com/illesnagy1) in [#1302](https://github.com/jdx/hk/pull/1302)

### 🐛 Bug Fixes

- **(builtins)** match root action metadata files in pinact globs by [@risu729](https://github.com/risu729) in [#1321](https://github.com/jdx/hk/pull/1321)
- **(ci)** target repository when publishing releases by [@jdx](https://github.com/jdx) in [#1292](https://github.com/jdx/hk/pull/1292)
- **(ci)** generate pkl builtins for release binaries by [@sahidvelji](https://github.com/sahidvelji) in [#1299](https://github.com/jdx/hk/pull/1299)
- **(config)** load scalar settings from pkl by [@jdx](https://github.com/jdx) in [#1307](https://github.com/jdx/hk/pull/1307)
- **(config)** scope a standalone-loaded subproject to its own directory by [@thespags](https://github.com/thespags) in [#1290](https://github.com/jdx/hk/pull/1290)
- **(hook)** honor the check and fix settings when selecting run type by [@jdx](https://github.com/jdx) in [#1318](https://github.com/jdx/hk/pull/1318)

### 📚 Documentation

- clarify lefthook stash management by [@jdx](https://github.com/jdx) in [#1297](https://github.com/jdx/hk/pull/1297)
- fix prose and factual errors in docs and CLI help by [@jdx](https://github.com/jdx) in [#1316](https://github.com/jdx/hk/pull/1316)

### ⚡ Performance

- **(ci)** reuse appliance-local mbx cache by [@jdx](https://github.com/jdx) in [#1317](https://github.com/jdx/hk/pull/1317)

### 🎨 Styling

- fix clippy lints for rust 1.98 by [@risu729](https://github.com/risu729) in [#1278](https://github.com/jdx/hk/pull/1278)

### 🧪 Testing

- run the hook-triggering commit outside a login shell by [@sahidvelji](https://github.com/sahidvelji) in [#1301](https://github.com/jdx/hk/pull/1301)

### 🛡️ Security

- **(deps)** update anthropics/claude-code-action action to v1.0.205 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1304](https://github.com/jdx/hk/pull/1304)
- add open graph share image by [@jdx](https://github.com/jdx) in [#1324](https://github.com/jdx/hk/pull/1324)
- complete social and search metadata by [@jdx](https://github.com/jdx) in [#1327](https://github.com/jdx/hk/pull/1327)
- enforce conventional commits by [@jdx](https://github.com/jdx) in [#1331](https://github.com/jdx/hk/pull/1331)

### 🔍 Other Changes

- **(ci)** restore mbx remote cache by [@jdx](https://github.com/jdx) in [#1288](https://github.com/jdx/hk/pull/1288)
- **(ci)** use runner-provided rust by [@jdx](https://github.com/jdx) in [#1310](https://github.com/jdx/hk/pull/1310)
- **(ci)** update mbx to 1.3.2 by [@jdx](https://github.com/jdx) in [#1309](https://github.com/jdx/hk/pull/1309)
- **(ci)** update mbx to 1.4.0 by [@jdx](https://github.com/jdx) in [#1312](https://github.com/jdx/hk/pull/1312)
- **(ci)** retry JavaScript dependency installation by [@jdx](https://github.com/jdx) in [#1314](https://github.com/jdx/hk/pull/1314)
- **(ci)** update performance runner image by [@jdx](https://github.com/jdx) in [#1320](https://github.com/jdx/hk/pull/1320)
- **(perf)** move benchmarks to dedicated runner by [@jdx](https://github.com/jdx) in [#1298](https://github.com/jdx/hk/pull/1298)
- **(release)** improve sponsor message by [@jdx](https://github.com/jdx) in [#1306](https://github.com/jdx/hk/pull/1306)
- **(release)** publish a signed packslip with each release by [@jdx](https://github.com/jdx) in [#1329](https://github.com/jdx/hk/pull/1329)
- **(release)** bump packslip action to v1.0.0 by [@jdx](https://github.com/jdx) in [#1332](https://github.com/jdx/hk/pull/1332)
- adopt mr-boxington 1.1 cargo shim by [@jdx](https://github.com/jdx) in [#1295](https://github.com/jdx/hk/pull/1295)
- update mr-boxington to 1.3.0 by [@jdx](https://github.com/jdx) in [#1300](https://github.com/jdx/hk/pull/1300)
- route mbx caching by runner provider by [@jdx](https://github.com/jdx) in [#1319](https://github.com/jdx/hk/pull/1319)
- reseed remote build cache by [@jdx](https://github.com/jdx) in [41cda8a](https://github.com/jdx/hk/commit/41cda8ae31e0a22e4a18077cf75fcb8a05954568)
- document remote cache seeding by [@jdx](https://github.com/jdx) in [7a44fe4](https://github.com/jdx/hk/commit/7a44fe49969e91f21ccbde14ca2d76d580127635)
- clarify cache seed authorization by [@jdx](https://github.com/jdx) in [d860a75](https://github.com/jdx/hk/commit/d860a759c8d1cb07b42378605678e6ef72ceb634)
- bump mbx to 1.6.0 by [@jdx](https://github.com/jdx) in [#1322](https://github.com/jdx/hk/pull/1322)
- configure Entire search by [@jdx](https://github.com/jdx) in [#1326](https://github.com/jdx/hk/pull/1326)
- adopt mbx 1.8.1 and benchmark its GitHub target cache by [@jdx](https://github.com/jdx) in [#1328](https://github.com/jdx/hk/pull/1328)
- use mr-boxington-action directly and retire the cache server from CI by [@jdx](https://github.com/jdx) in [#1330](https://github.com/jdx/hk/pull/1330)

### 📦️ Dependency Updates

- update jdx/mise-action action to v4.3.0 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1305](https://github.com/jdx/hk/pull/1305)
- update anthropics/claude-code-action action to v1.0.206 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1313](https://github.com/jdx/hk/pull/1313)

### New Contributors

- @thespags made their first contribution in [#1290](https://github.com/jdx/hk/pull/1290)
- @illesnagy1 made their first contribution in [#1302](https://github.com/jdx/hk/pull/1302)

## [1.57.0](https://github.com/jdx/hk/compare/v1.56.1..v1.57.0) - 2026-08-30

### 🚀 Features

- **(builtins)** add go_fix linter by [@sahidvelji](https://github.com/sahidvelji) in [#1224](https://github.com/jdx/hk/pull/1224)
- **(builtins)** add ls_lint linter by [@sahidvelji](https://github.com/sahidvelji) in [#1238](https://github.com/jdx/hk/pull/1238)
- **(builtins)** add golangci_lint_fmt formatter by [@sahidvelji](https://github.com/sahidvelji) in [#1244](https://github.com/jdx/hk/pull/1244)
- **(builtins)** add shellcheck fix via check_diff by [@sahidvelji](https://github.com/sahidvelji) in [#1237](https://github.com/jdx/hk/pull/1237)
- **(pkl)** embed the matching-version pkl package by [@sahidvelji](https://github.com/sahidvelji) in [#1218](https://github.com/jdx/hk/pull/1218)
- **(step)** render `dir` through tera by [@sahidvelji](https://github.com/sahidvelji) in [#1219](https://github.com/jdx/hk/pull/1219)
- **(step)** recheck applied diffs by [@jdx](https://github.com/jdx) in [#1243](https://github.com/jdx/hk/pull/1243)
- **(step)** allow configured command failures by [@jdx](https://github.com/jdx) in [#1291](https://github.com/jdx/hk/pull/1291)

### 🐛 Bug Fixes

- **(builtins)** repair Go linters that report success on bad code by [@sahidvelji](https://github.com/sahidvelji) in [#1225](https://github.com/jdx/hk/pull/1225)
- **(builtins)** broaden gomod_tidy glob to run tidy on .go changes by [@sahidvelji](https://github.com/sahidvelji) in [#1236](https://github.com/jdx/hk/pull/1236)
- **(builtins)** stage gomod_tidy manifest updates by [@jdx](https://github.com/jdx) in [#1240](https://github.com/jdx/hk/pull/1240)
- **(builtins)** recheck partial diff fixes by [@jdx](https://github.com/jdx) in [#1245](https://github.com/jdx/hk/pull/1245)
- **(builtins)** correct gitleaks scan modes by [@jdx](https://github.com/jdx) in [#1248](https://github.com/jdx/hk/pull/1248)
- **(stash)** skip empty pathspec stashes by [@jdx](https://github.com/jdx) in [#1283](https://github.com/jdx/hk/pull/1283)
- **(step)** resolve Windows command shims by [@jdx](https://github.com/jdx) in [#1221](https://github.com/jdx/hk/pull/1221)
- **(step)** relativize workspace paths to step directory by [@jdx](https://github.com/jdx) in [#1242](https://github.com/jdx/hk/pull/1242)

### 📚 Documentation

- clarify subproject monorepo setup by [@jdx](https://github.com/jdx) in [#1239](https://github.com/jdx/hk/pull/1239)
- improve onboarding and navigation by [@jdx](https://github.com/jdx) in [#1247](https://github.com/jdx/hk/pull/1247)
- disable code ligatures by [@jdx](https://github.com/jdx) in [#1264](https://github.com/jdx/hk/pull/1264)
- publish llms.txt index by [@jdx](https://github.com/jdx) in [#1272](https://github.com/jdx/hk/pull/1272)

### 🛡️ Security

- add sponsor logos to readme by [@jdx](https://github.com/jdx) in [#1250](https://github.com/jdx/hk/pull/1250)

### 🔍 Other Changes

- **(ci)** adopt mbx for Rust builds by [@jdx](https://github.com/jdx) in [#1229](https://github.com/jdx/hk/pull/1229)
- **(ci)** restrict trusted mbx runs to jdx by [@jdx](https://github.com/jdx) in [#1254](https://github.com/jdx/hk/pull/1254)
- **(ci)** isolate mbx OIDC permissions by [@jdx](https://github.com/jdx) in [#1258](https://github.com/jdx/hk/pull/1258)
- **(ci)** compare mbx with rust-cache by [@jdx](https://github.com/jdx) in [#1267](https://github.com/jdx/hk/pull/1267)
- **(ci)** adopt mbx 0.5.4 by [@jdx](https://github.com/jdx) in [#1279](https://github.com/jdx/hk/pull/1279)
- **(ci)** pin mr-boxington-action v1.0.1 by [@jdx](https://github.com/jdx) in [#1280](https://github.com/jdx/hk/pull/1280)
- **(ci)** use default Rust for cache benchmark by [@jdx](https://github.com/jdx) in [#1284](https://github.com/jdx/hk/pull/1284)
- **(ci)** bump mr-boxington action by [@jdx](https://github.com/jdx) in [#1282](https://github.com/jdx/hk/pull/1282)
- **(ci)** use server cache for dispatched benchmarks by [@jdx](https://github.com/jdx) in [#1285](https://github.com/jdx/hk/pull/1285)
- **(ci)** adopt mbx 0.7.0 by [@jdx](https://github.com/jdx) in [#1286](https://github.com/jdx/hk/pull/1286)
- **(sponsors)** replace 37signals with omacom foundation by [@jdx](https://github.com/jdx) in [#1249](https://github.com/jdx/hk/pull/1249)
- generate release notes before publishing by [@jdx](https://github.com/jdx) in [#1227](https://github.com/jdx/hk/pull/1227)
- automate generated cli versions by [@jdx](https://github.com/jdx) in [#1252](https://github.com/jdx/hk/pull/1252)
- seed mbx cache for fork PRs by [@jdx](https://github.com/jdx) in [#1262](https://github.com/jdx/hk/pull/1262)
- notarize the macOS release binary by [@jdx](https://github.com/jdx) in [#1266](https://github.com/jdx/hk/pull/1266)
- benchmark mbx against rust-cache on Linux by [@jdx](https://github.com/jdx) in [#1275](https://github.com/jdx/hk/pull/1275)
- remove pinned rust toolchain by [@jdx](https://github.com/jdx) in [#1235](https://github.com/jdx/hk/pull/1235)
- back mbx with the GitHub Actions cache alone by [@jdx](https://github.com/jdx) in [#1287](https://github.com/jdx/hk/pull/1287)

### 📦️ Dependency Updates

- update rust crate pklr to v1.5.0 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1222](https://github.com/jdx/hk/pull/1222)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1226](https://github.com/jdx/hk/pull/1226)
- bump usage to 6.4.0 by [@jdx](https://github.com/jdx) in [#1228](https://github.com/jdx/hk/pull/1228)
- update anthropics/claude-code-action action to v1.0.194 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1230](https://github.com/jdx/hk/pull/1230)
- update jdx/mise-action action to v4.2.5 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1231](https://github.com/jdx/hk/pull/1231)
- update rust crate demand to v2.1.0 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1241](https://github.com/jdx/hk/pull/1241)
- update anthropics/claude-code-action action to v1.0.195 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1251](https://github.com/jdx/hk/pull/1251)
- update rust crate pklr to v1.5.1 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1260](https://github.com/jdx/hk/pull/1260)
- bump usage to 6.4.1 by [@jdx](https://github.com/jdx) in [#1273](https://github.com/jdx/hk/pull/1273)
- bump tak and mbx by [@jdx](https://github.com/jdx) in [#1274](https://github.com/jdx/hk/pull/1274)
- remove rust toolchain pins by [@jdx](https://github.com/jdx) in [#1276](https://github.com/jdx/hk/pull/1276)

### New Contributors

- @sahidvelji made their first contribution in [#1237](https://github.com/jdx/hk/pull/1237)

## [1.56.1](https://github.com/jdx/hk/compare/v1.56.0..v1.56.1) - 2026-08-23

### 🚜 Refactor

- replace clap with usage by [@jdx](https://github.com/jdx) in [#1211](https://github.com/jdx/hk/pull/1211)

### 📚 Documentation

- fix mobile banner and homepage overflow by [@jdx](https://github.com/jdx) in [#1213](https://github.com/jdx/hk/pull/1213)

### 📦️ Dependency Updates

- update rust crate expr-lang to v2.1.0 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1217](https://github.com/jdx/hk/pull/1217)

## [1.56.0](https://github.com/jdx/hk/compare/v1.55.0..v1.56.0) - 2026-08-19

### 🚀 Features

- **(builtins)** support pinact v3 and v4 by [@risu729](https://github.com/risu729) in [#1195](https://github.com/jdx/hk/pull/1195)
- **(pkl)** persist packages for offline evaluation by [@jdx](https://github.com/jdx) in [#1199](https://github.com/jdx/hk/pull/1199)

### 🐛 Bug Fixes

- **(builtins)** preserve file argument boundaries by [@jdx](https://github.com/jdx) in [#1194](https://github.com/jdx/hk/pull/1194)
- **(config)** allow steps to include binary files by [@jdx](https://github.com/jdx) in [#1190](https://github.com/jdx/hk/pull/1190)
- **(hook)** preserve worktree root for scoped steps by [@jdx](https://github.com/jdx) in [#1200](https://github.com/jdx/hk/pull/1200)
- **(pre-push)** peel annotated tags before diffing by [@jdx](https://github.com/jdx) in [#1197](https://github.com/jdx/hk/pull/1197)
- **(step)** preserve condition compatibility with expr v2 by [@jdx](https://github.com/jdx) in [#1212](https://github.com/jdx/hk/pull/1212)

### 🔍 Other Changes

- **(pkl)** upgrade formatter to 0.32.1 by [@jdx](https://github.com/jdx) in [#1203](https://github.com/jdx/hk/pull/1203)
- Add `HK_OUTPUT_FILE` env var to control the output file location by [@signadou](https://github.com/signadou) in [#1204](https://github.com/jdx/hk/pull/1204)

### 📦️ Dependency Updates

- update anthropics/claude-code-action action to v1.0.185 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1191](https://github.com/jdx/hk/pull/1191)
- update dependency vitest to v4 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1186](https://github.com/jdx/hk/pull/1186)
- update dependency vite to v8 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1185](https://github.com/jdx/hk/pull/1185)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1202](https://github.com/jdx/hk/pull/1202)
- update anthropics/claude-code-action action to v1.0.190 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1205](https://github.com/jdx/hk/pull/1205)
- update dependency @testing-library/jest-dom to v7.0.1 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1206](https://github.com/jdx/hk/pull/1206)
- update rust crate shell-quote to 0.8 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1207](https://github.com/jdx/hk/pull/1207)
- update jdx/renovate-config digest to 75abd12 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1208](https://github.com/jdx/hk/pull/1208)
- update anthropics/claude-code-action action to v1.0.191 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1209](https://github.com/jdx/hk/pull/1209)

### New Contributors

- @signadou made their first contribution in [#1204](https://github.com/jdx/hk/pull/1204)

## [1.55.0](https://github.com/jdx/hk/compare/v1.54.1..v1.55.0) - 2026-08-11

### 🚀 Features

- **(agent)** generate coding-agent integrations by [@jdx](https://github.com/jdx) in [#1171](https://github.com/jdx/hk/pull/1171)
- **(builtins)** add kingfisher secret scanner by [@thoroc](https://github.com/thoroc) in [#1160](https://github.com/jdx/hk/pull/1160)
- **(builtins)** classify command effects by [@jdx](https://github.com/jdx) in [#1167](https://github.com/jdx/hk/pull/1167)
- **(check)** add normalized diagnostics and SARIF by [@jdx](https://github.com/jdx) in [#1168](https://github.com/jdx/hk/pull/1168)
- **(mcp)** expose hk to coding agents by [@jdx](https://github.com/jdx) in [#1169](https://github.com/jdx/hk/pull/1169)
- **(mcp)** add interactive hk dashboard by [@jdx](https://github.com/jdx) in [#1170](https://github.com/jdx/hk/pull/1170)
- **(run)** add agent-friendly execution scoping by [@jdx](https://github.com/jdx) in [#1162](https://github.com/jdx/hk/pull/1162)
- **(run)** add structured execution results by [@jdx](https://github.com/jdx) in [#1163](https://github.com/jdx/hk/pull/1163)
- **(step)** add command effect safety by [@jdx](https://github.com/jdx) in [#1166](https://github.com/jdx/hk/pull/1166)

### 🐛 Bug Fixes

- **(check)** exclude deleted paths from ref checks by [@jdx](https://github.com/jdx) in [#1177](https://github.com/jdx/hk/pull/1177)
- **(docs)** keep search modal above site navigation by [@jdx](https://github.com/jdx) in [#1188](https://github.com/jdx/hk/pull/1188)
- **(step)** support argv prefixes for structured commands by [@jdx](https://github.com/jdx) in [#1175](https://github.com/jdx/hk/pull/1175)

### 🧪 Testing

- **(init)** decouple agent docs assertion from releases by [@jdx](https://github.com/jdx) in [#1187](https://github.com/jdx/hk/pull/1187)

### 📦️ Dependency Updates

- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1151](https://github.com/jdx/hk/pull/1151)
- simplify cargo version requirements by [@jdx](https://github.com/jdx) in [#1161](https://github.com/jdx/hk/pull/1161)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1173](https://github.com/jdx/hk/pull/1173)
- update zizmorcore/zizmor-action action to v0.6.2 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1180](https://github.com/jdx/hk/pull/1180)
- update jdx/mise-action action to v4.2.4 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1179](https://github.com/jdx/hk/pull/1179)
- update anthropics/claude-code-action action to v1.0.184 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1178](https://github.com/jdx/hk/pull/1178)
- update dependency @testing-library/jest-dom to v7 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1182](https://github.com/jdx/hk/pull/1182)
- update dependency jsdom to v30 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1183](https://github.com/jdx/hk/pull/1183)
- update dependency typescript to v7 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1184](https://github.com/jdx/hk/pull/1184)
- update jdx/mise-action action to v4.2.4 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1181](https://github.com/jdx/hk/pull/1181)

### New Contributors

- @thoroc made their first contribution in [#1160](https://github.com/jdx/hk/pull/1160)

## [1.54.1](https://github.com/jdx/hk/compare/v1.54.0..v1.54.1) - 2026-08-07

### 🐛 Bug Fixes

- **(builtins)** detect extensionless python scripts with ruff by [@jdx](https://github.com/jdx) in [#1147](https://github.com/jdx/hk/pull/1147)
- **(config)** report min_hk_version errors without panicking by [@smasato](https://github.com/smasato) in [#1143](https://github.com/jdx/hk/pull/1143)
- **(conventional-commit)** allow fixup!, squash!, and amend! commit prefixes by [@smasato](https://github.com/smasato) in [#1142](https://github.com/jdx/hk/pull/1142)
- **(hook)** suggest serialization for git index lock failures by [@jdx](https://github.com/jdx) in [#1140](https://github.com/jdx/hk/pull/1140)
- **(stash)** preserve unstaged fixer output by [@jdx](https://github.com/jdx) in [#1145](https://github.com/jdx/hk/pull/1145)

### 🔍 Other Changes

- run perf jobs on bamboo by [@jdx](https://github.com/jdx) in [#1148](https://github.com/jdx/hk/pull/1148)

### 📦️ Dependency Updates

- update anthropics/claude-code-action action to v1.0.183 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1152](https://github.com/jdx/hk/pull/1152)
- update dependency github:jdx/tak to v0.0.5 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1153](https://github.com/jdx/hk/pull/1153)
- update jdx/mise-action action to v4.2.3 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1154](https://github.com/jdx/hk/pull/1154)
- update rust crate pklr to v1.3.0 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1156](https://github.com/jdx/hk/pull/1156)
- update zizmorcore/zizmor-action action to v0.6.1 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1155](https://github.com/jdx/hk/pull/1155)
- update rust crate clap_usage to v5 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1157](https://github.com/jdx/hk/pull/1157)

## [1.54.0](https://github.com/jdx/hk/compare/v1.53.0..v1.54.0) - 2026-07-31

### 🚀 Features

- **(check)** add focused diagnostics for failed files by [@jdx](https://github.com/jdx) in [#1123](https://github.com/jdx/hk/pull/1123)
- **(usage)** declare what each command does to the world by [@jdx](https://github.com/jdx) in [#1121](https://github.com/jdx/hk/pull/1121)

### 🐛 Bug Fixes

- **(builtins)** pass --quiet to tombi-format by [@jdx](https://github.com/jdx) in [#1117](https://github.com/jdx/hk/pull/1117)
- **(builtins)** oxlint does not error for unmatched patterns by [@CallumKerson](https://github.com/CallumKerson) in [#1119](https://github.com/jdx/hk/pull/1119)

### 📚 Documentation

- **(contributing)** standardize AI disclosures by [@jdx](https://github.com/jdx) in [#1128](https://github.com/jdx/hk/pull/1128)

### ⚡ Performance

- **(release)** add PGO and BOLT optimization pipeline by [@jdx](https://github.com/jdx) in [#1136](https://github.com/jdx/hk/pull/1136)
- **(util)** optimize `mixed-line-ending` and `check-merge-conflict` using `memchr` crate by [@astei](https://github.com/astei) in [#1115](https://github.com/jdx/hk/pull/1115)
- track instruction counts, and gate pull requests on them by [@jdx](https://github.com/jdx) in [#1125](https://github.com/jdx/hk/pull/1125)

### 🧪 Testing

- **(builtins)** exclude hono from textlint trust policy by [@jdx](https://github.com/jdx) in [#1120](https://github.com/jdx/hk/pull/1120)

### 📦️ Dependency Updates

- update zizmorcore/zizmor-action action to v0.6.0 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1112](https://github.com/jdx/hk/pull/1112)
- update anthropics/claude-code-action action to v1.0.176 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1108](https://github.com/jdx/hk/pull/1108)
- update jdx/renovate-config digest to 5fee46e by [@renovate[bot]](https://github.com/renovate[bot]) in [#1107](https://github.com/jdx/hk/pull/1107)
- update rust crate clx to v2.1.1 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1111](https://github.com/jdx/hk/pull/1111)
- update namespacelabs/nscloud-cache-action action to v1.6.1 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1110](https://github.com/jdx/hk/pull/1110)
- update rust crate infer to 0.22 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1113](https://github.com/jdx/hk/pull/1113)
- update jdx/mise-action action to v4.2.1 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1109](https://github.com/jdx/hk/pull/1109)
- update demand by [@jdx](https://github.com/jdx) in [#1124](https://github.com/jdx/hk/pull/1124)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1126](https://github.com/jdx/hk/pull/1126)
- use rust-aware cargo resolver by [@jdx](https://github.com/jdx) in [#1127](https://github.com/jdx/hk/pull/1127)
- update anthropics/claude-code-action action to v1.0.179 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1131](https://github.com/jdx/hk/pull/1131)
- update jdx/pr-closer action to v1.2.0 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1132](https://github.com/jdx/hk/pull/1132)
- update actions/checkout action to v7.0.1 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1130](https://github.com/jdx/hk/pull/1130)
- update jdx/renovate-config digest to aa7a43b by [@renovate[bot]](https://github.com/renovate[bot]) in [#1129](https://github.com/jdx/hk/pull/1129)
- update rust crate clx to v3 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1133](https://github.com/jdx/hk/pull/1133)
- update jdx/renovate-config digest to d4f71e1 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1134](https://github.com/jdx/hk/pull/1134)
- update anthropics/claude-code-action action to v1.0.180 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1135](https://github.com/jdx/hk/pull/1135)

### New Contributors

- @astei made their first contribution in [#1115](https://github.com/jdx/hk/pull/1115)

## [1.53.0](https://github.com/jdx/hk/compare/v1.52.0..v1.53.0) - 2026-07-23

### 🚀 Features

- **(builtins)** add cargo-deny by [@risu729](https://github.com/risu729) in [#1081](https://github.com/jdx/hk/pull/1081)

### 🐛 Bug Fixes

- **(hook)** don't stash when a hook has no steps to run by [@jdx](https://github.com/jdx) in [#1106](https://github.com/jdx/hk/pull/1106)
- **(step)** unblock dependents after failed dependency by [@jdx](https://github.com/jdx) in [#1099](https://github.com/jdx/hk/pull/1099)

### ⚡ Performance

- **(config)** cache resolved config in-process by [@mharris-figma](https://github.com/mharris-figma) in [#1104](https://github.com/jdx/hk/pull/1104)
- **(hook)** skip final status outside debug logging by [@mharris-figma](https://github.com/mharris-figma) in [#1102](https://github.com/jdx/hk/pull/1102)

### 🔍 Other Changes

- **(git)** pass --end-of-options before untrusted revs by [@sshine](https://github.com/sshine) in [#1101](https://github.com/jdx/hk/pull/1101)

### New Contributors

- @mharris-figma made their first contribution in [#1104](https://github.com/jdx/hk/pull/1104)

## [1.52.0](https://github.com/jdx/hk/compare/v1.51.0..v1.52.0) - 2026-07-21

### 🚀 Features

- **(builtins)** add rumdl formatter by [@risu729](https://github.com/risu729) in [#1080](https://github.com/jdx/hk/pull/1080)
- **(check)** add --unstaged flag to lint working-tree changes only by [@jdx](https://github.com/jdx) in [#1093](https://github.com/jdx/hk/pull/1093)
- **(config)** add subprojects for nested hk configs in monorepos by [@jdx](https://github.com/jdx) in [#1094](https://github.com/jdx/hk/pull/1094)

### 🐛 Bug Fixes

- **(builtins)** allow detached HEAD for branch guard by [@jdx](https://github.com/jdx) in [#1075](https://github.com/jdx/hk/pull/1075)
- **(builtins)** avoid batching mise formatter by [@risu729](https://github.com/risu729) in [#1079](https://github.com/jdx/hk/pull/1079)
- **(config)** correct swapped versions in min_hk_version error message by [@smasato](https://github.com/smasato) in [#1070](https://github.com/jdx/hk/pull/1070)
- **(conventional-commit)** reject empty and malformed scopes by [@LordAizen1](https://github.com/LordAizen1) in [#1071](https://github.com/jdx/hk/pull/1071)
- **(git)** lint against empty remote (base ref unresolvable) by [@sshine](https://github.com/sshine) in [#1090](https://github.com/jdx/hk/pull/1090)
- **(util)** skip configuration loading by [@jdx](https://github.com/jdx) in [#1078](https://github.com/jdx/hk/pull/1078)

### 📚 Documentation

- **(builtins)** use correct annotations key so docs group by category by [@smasato](https://github.com/smasato) in [#1088](https://github.com/jdx/hk/pull/1088)
- **(config)** document min_hk_version property by [@smasato](https://github.com/smasato) in [#1069](https://github.com/jdx/hk/pull/1069)
- fix sponsor logo rendering in footer by [@smasato](https://github.com/smasato) in [#1087](https://github.com/jdx/hk/pull/1087)

### 🔍 Other Changes

- regenerate aube-lock.yaml on renovate branches by [@jdx](https://github.com/jdx) in [#1092](https://github.com/jdx/hk/pull/1092)

### 📦️ Dependency Updates

- bump communique to 1.2.3 by [@jdx](https://github.com/jdx) in [#1073](https://github.com/jdx/hk/pull/1073)
- update anthropics/claude-code-action action to v1.0.170 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1082](https://github.com/jdx/hk/pull/1082)
- update rust crate pklr to v1.2.0 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1083](https://github.com/jdx/hk/pull/1083)
- update anthropics/claude-code-action action to v1.0.171 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1086](https://github.com/jdx/hk/pull/1086)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1091](https://github.com/jdx/hk/pull/1091)
- remove unused typescript and dead typescript-eslint by [@jdx](https://github.com/jdx) in [#1095](https://github.com/jdx/hk/pull/1095)

### New Contributors

- @sshine made their first contribution in [#1090](https://github.com/jdx/hk/pull/1090)
- @LordAizen1 made their first contribution in [#1071](https://github.com/jdx/hk/pull/1071)

## [1.51.0](https://github.com/jdx/hk/compare/v1.50.0..v1.51.0) - 2026-07-14

### 🚀 Features

- **(builtins)** add sherif linter by [@smasato](https://github.com/smasato) in [#1062](https://github.com/jdx/hk/pull/1062)
- **(config)** add disjunctive file selectors by [@risu729](https://github.com/risu729) in [#1055](https://github.com/jdx/hk/pull/1055)
- **(step)** add structured argv commands by [@jdx](https://github.com/jdx) in [#1067](https://github.com/jdx/hk/pull/1067)

### 🐛 Bug Fixes

- **(install)** avoid duplicating config hook arguments by [@jdx](https://github.com/jdx) in [#1065](https://github.com/jdx/hk/pull/1065)
- **(stash)** wait for transient index locks by [@jdx](https://github.com/jdx) in [#1060](https://github.com/jdx/hk/pull/1060)
- **(step)** respect linux argument size limit by [@jdx](https://github.com/jdx) in [#1066](https://github.com/jdx/hk/pull/1066)
- make --quiet and --silent suppress progress output by [@smasato](https://github.com/smasato) in [#1058](https://github.com/jdx/hk/pull/1058)

### 📚 Documentation

- align social links icons vertically center by [@smasato](https://github.com/smasato) in [#1059](https://github.com/jdx/hk/pull/1059)

### 🧪 Testing

- **(step)** make check list failure test deterministic by [@jdx](https://github.com/jdx) in [#1068](https://github.com/jdx/hk/pull/1068)

### 🛡️ Security

- **(deps)** update namespacelabs/nscloud-cache-action action to v1.6.0 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1054](https://github.com/jdx/hk/pull/1054)

### 🔍 Other Changes

- **(release)** skip ai reviews for release prs by [@jdx](https://github.com/jdx) in [#1049](https://github.com/jdx/hk/pull/1049)
- gate autorelease on fix and feat commits by [@jdx](https://github.com/jdx) in [#1046](https://github.com/jdx/hk/pull/1046)

### 📦️ Dependency Updates

- update anthropics/claude-code-action action to v1.0.163 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1051](https://github.com/jdx/hk/pull/1051)
- update rust crate pklr to v1.1.3 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1053](https://github.com/jdx/hk/pull/1053)
- update rust crate demand to v2.0.3 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1052](https://github.com/jdx/hk/pull/1052)
- update anthropics/claude-code-action action to v1.0.165 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1057](https://github.com/jdx/hk/pull/1057)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1064](https://github.com/jdx/hk/pull/1064)

## [1.50.0](https://github.com/jdx/hk/compare/v1.49.0..v1.50.0) - 2026-07-06

### 🚀 Features

- **(builtins)** add textlint linter by [@smasato](https://github.com/smasato) in [#1036](https://github.com/jdx/hk/pull/1036)

### 🐛 Bug Fixes

- **(config)** read string settings from live git config by [@jdx](https://github.com/jdx) in [#1042](https://github.com/jdx/hk/pull/1042)
- **(hook)** scope pre-commit files to staged changes by [@jdx](https://github.com/jdx) in [#1023](https://github.com/jdx/hk/pull/1023)
- **(install)** run installed pre-commit hooks staged by [@jdx](https://github.com/jdx) in [#1043](https://github.com/jdx/hk/pull/1043)
- **(step)** prefer check_list_files in check-first by [@risu729](https://github.com/risu729) in [#1038](https://github.com/jdx/hk/pull/1038)
- include staged renames in staged files list by [@smasato](https://github.com/smasato) in [#1035](https://github.com/jdx/hk/pull/1035)

### 📚 Documentation

- fix stale defaults, broken links, and invalid examples by [@jdx](https://github.com/jdx) in [#1022](https://github.com/jdx/hk/pull/1022)
- redesign logo as vector hook wordmark by [@jdx](https://github.com/jdx) in [#1041](https://github.com/jdx/hk/pull/1041)

### ⚡ Performance

- **(config)** share resolved config cache by content by [@jdx](https://github.com/jdx) in [#1044](https://github.com/jdx/hk/pull/1044)

### 🔍 Other Changes

- stop running cargo update in release task by [@jdx](https://github.com/jdx) in [#1020](https://github.com/jdx/hk/pull/1020)
- Update sponsor references for jdx.dev by [@jdx](https://github.com/jdx) in [#1024](https://github.com/jdx/hk/pull/1024)
- use release backends for cargo tools by [@jdx](https://github.com/jdx) in [#1040](https://github.com/jdx/hk/pull/1040)
- schedule releases for Monday morning by [@jdx](https://github.com/jdx) in [#1045](https://github.com/jdx/hk/pull/1045)

### 📦️ Dependency Updates

- update anthropics/claude-code-action action to v1.0.158 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1026](https://github.com/jdx/hk/pull/1026)
- update zizmorcore/zizmor-action action to v0.5.7 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1027](https://github.com/jdx/hk/pull/1027)
- update rust crate tera to v2 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1028](https://github.com/jdx/hk/pull/1028)
- update anthropics/claude-code-action action to v1.0.159 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1029](https://github.com/jdx/hk/pull/1029)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1039](https://github.com/jdx/hk/pull/1039)

## [1.49.0](https://github.com/jdx/hk/compare/v1.48.0..v1.49.0) - 2026-07-01

### 🚀 Features

- **(builtins)** use `types = List("text")` instead of `glob = "**/*"` for  text-only hooks by [@hituzi-no-sippo](https://github.com/hituzi-no-sippo) in [#997](https://github.com/jdx/hk/pull/997)
- **(builtins)** add rubocop_server linter with --server mode by [@andyw8](https://github.com/andyw8) in [#995](https://github.com/jdx/hk/pull/995)
- **(builtins)** add .config/ and pyproject.toml project indicators for ryl by [@hituzi-no-sippo](https://github.com/hituzi-no-sippo) in [#998](https://github.com/jdx/hk/pull/998)
- **(builtins)** add shellharden linter by [@hituzi-no-sippo](https://github.com/hituzi-no-sippo) in [#996](https://github.com/jdx/hk/pull/996)

### 🐛 Bug Fixes

- **(builtins)** update betterleaks tests for aws composite rule by [@risu729](https://github.com/risu729) in [#1006](https://github.com/jdx/hk/pull/1006)
- **(stash)** preserve tail deletion after overlapping worktree hunk by [@jdx](https://github.com/jdx) in [#990](https://github.com/jdx/hk/pull/990)

### 📚 Documentation

- link to all sponsors by [@jdx](https://github.com/jdx) in [#991](https://github.com/jdx/hk/pull/991)
- clarify contribution fit by [@jdx](https://github.com/jdx) in [#992](https://github.com/jdx/hk/pull/992)

### 🧪 Testing

- **(setup)** fix ci-nogit failures from mise and aube upstream changes by [@hituzi-no-sippo](https://github.com/hituzi-no-sippo) in [#1002](https://github.com/jdx/hk/pull/1002)

### 🛡️ Security

- **(deps)** update actions/checkout action to v6.0.3 by [@renovate[bot]](https://github.com/renovate[bot]) in [#984](https://github.com/jdx/hk/pull/984)

### 🔍 Other Changes

- **(ci)** bump pr-closer action by [@jdx](https://github.com/jdx) in [#989](https://github.com/jdx/hk/pull/989)
- **(ci)** use shared coderabbit config by [@jdx](https://github.com/jdx) in [#993](https://github.com/jdx/hk/pull/993)
- **(ci)** fix nscloud cache action version comments by [@jdx](https://github.com/jdx) in [#1019](https://github.com/jdx/hk/pull/1019)
- Enable Entire for Codex by [@jdx](https://github.com/jdx) in [#1010](https://github.com/jdx/hk/pull/1010)

### 📦️ Dependency Updates

- update jdx/mise-action action to v4.1.0 by [@renovate[bot]](https://github.com/renovate[bot]) in [#987](https://github.com/jdx/hk/pull/987)
- update anthropics/claude-code-action action to v1.0.137 by [@renovate[bot]](https://github.com/renovate[bot]) in [#986](https://github.com/jdx/hk/pull/986)
- update anthropics/claude-code-action action to v1.0.146 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1000](https://github.com/jdx/hk/pull/1000)
- lock file maintenance lockfile maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#994](https://github.com/jdx/hk/pull/994)
- update anthropics/claude-code-action action to v1.0.152 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1012](https://github.com/jdx/hk/pull/1012)
- update actions-rust-lang/setup-rust-toolchain digest to 166cdcf by [@renovate[bot]](https://github.com/renovate[bot]) in [#1011](https://github.com/jdx/hk/pull/1011)
- update rust crate itertools to 0.15 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1014](https://github.com/jdx/hk/pull/1014)
- update jdx/mise-action action to v4.2.0 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1013](https://github.com/jdx/hk/pull/1013)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#1016](https://github.com/jdx/hk/pull/1016)
- update actions/checkout action to v7 by [@renovate[bot]](https://github.com/renovate[bot]) in [#1015](https://github.com/jdx/hk/pull/1015)
- exempt pklr from release age by [@jdx](https://github.com/jdx) in [#1017](https://github.com/jdx/hk/pull/1017)
- bump pklr to 1.1.1 by [@jdx](https://github.com/jdx) in [#1018](https://github.com/jdx/hk/pull/1018)

### New Contributors

- @risu729 made their first contribution in [#1006](https://github.com/jdx/hk/pull/1006)
- @andyw8 made their first contribution in [#995](https://github.com/jdx/hk/pull/995)

## [1.48.0](https://github.com/jdx/hk/compare/v1.47.0..v1.48.0) - 2026-06-11

### 🚀 Features

- **(builtins)** add aqua update-checksum config to hk builtin config by [@hituzi-no-sippo](https://github.com/hituzi-no-sippo) in [#977](https://github.com/jdx/hk/pull/977)
- **(builtins)** use `check_diff` for ryl and ryl_markdown builtins by [@hituzi-no-sippo](https://github.com/hituzi-no-sippo) in [#978](https://github.com/jdx/hk/pull/978)
- **(config)** inherit step settings from groups by [@RobertDeRose](https://github.com/RobertDeRose) in [#982](https://github.com/jdx/hk/pull/982)
- update RuboCop builtin file filter by [@hituzi-no-sippo](https://github.com/hituzi-no-sippo) in [#969](https://github.com/jdx/hk/pull/969)

### 🐛 Bug Fixes

- **(pkl)** bump pklr to 1.0.6 by [@jdx](https://github.com/jdx) in [#983](https://github.com/jdx/hk/pull/983)

### New Contributors

- @RobertDeRose made their first contribution in [#982](https://github.com/jdx/hk/pull/982)

## [1.47.0](https://github.com/jdx/hk/compare/v1.46.0..v1.47.0) - 2026-06-09

### 🚀 Features

- **(builtins)** update ryl config with fix and check_list_files support by [@hituzi-no-sippo](https://github.com/hituzi-no-sippo) in [#967](https://github.com/jdx/hk/pull/967)
- **(builtins)** add ryl markdown config to hk builtin config by [@hituzi-no-sippo](https://github.com/hituzi-no-sippo) in [#968](https://github.com/jdx/hk/pull/968)
- **(builtins)** add hk test config to hk builtin config by [@hituzi-no-sippo](https://github.com/hituzi-no-sippo) in [#973](https://github.com/jdx/hk/pull/973)
- **(pkl)** default to pklr backend by [@jdx](https://github.com/jdx) in [#976](https://github.com/jdx/hk/pull/976)
- add sponsors command by [@jdx](https://github.com/jdx) in [#961](https://github.com/jdx/hk/pull/961)

### 🐛 Bug Fixes

- **(check)** fall back when merge base is missing by [@jdx](https://github.com/jdx) in [#975](https://github.com/jdx/hk/pull/975)
- **(sponsors)** remove singular sponsor link by [@jdx](https://github.com/jdx) in [#962](https://github.com/jdx/hk/pull/962)
- **(stash)** don't split last-line edits of partially-staged files on restore by [@ad1269](https://github.com/ad1269) in [#966](https://github.com/jdx/hk/pull/966)
- **(step)** account for cmd command-line limit by [@jdx](https://github.com/jdx) in [#974](https://github.com/jdx/hk/pull/974)

### 📚 Documentation

- add sponsor footer by [@jdx](https://github.com/jdx) in [#960](https://github.com/jdx/hk/pull/960)

### 🔍 Other Changes

- **(ci)** fix zizmor version comments by [@jdx](https://github.com/jdx) in [#964](https://github.com/jdx/hk/pull/964)
- **(ci)** use pr-closer action by [@jdx](https://github.com/jdx) in [#963](https://github.com/jdx/hk/pull/963)

### 📦️ Dependency Updates

- update zizmorcore/zizmor-action action to v0.5.6 by [@renovate[bot]](https://github.com/renovate[bot]) in [#955](https://github.com/jdx/hk/pull/955)
- update anthropics/claude-code-action action to v1.0.131 by [@renovate[bot]](https://github.com/renovate[bot]) in [#954](https://github.com/jdx/hk/pull/954)
- update rust crate git2 to 0.21 by [@renovate[bot]](https://github.com/renovate[bot]) in [#956](https://github.com/jdx/hk/pull/956)
- update anthropics/claude-code-action action to v1.0.132 by [@renovate[bot]](https://github.com/renovate[bot]) in [#958](https://github.com/jdx/hk/pull/958)

### New Contributors

- @ad1269 made their first contribution in [#966](https://github.com/jdx/hk/pull/966)

## [1.46.0](https://github.com/jdx/hk/compare/v1.45.0..v1.46.0) - 2026-05-27

### 🚀 Features

- **(builtins)** add oxfmt config to hk builtin config by [@hituzi-no-sippo](https://github.com/hituzi-no-sippo) in [#914](https://github.com/jdx/hk/pull/914)
- **(builtins)** add vite-plus builtin configs to hk by [@hituzi-no-sippo](https://github.com/hituzi-no-sippo) in [#913](https://github.com/jdx/hk/pull/913)
- **(install)** skip local install when hk is configured globally by [@jdx](https://github.com/jdx) in [#934](https://github.com/jdx/hk/pull/934)
- **(run)** add staged-only hook scope by [@jdx](https://github.com/jdx) in [#950](https://github.com/jdx/hk/pull/950)
- update oxlint hook by [@hituzi-no-sippo](https://github.com/hituzi-no-sippo) in [#911](https://github.com/jdx/hk/pull/911)

### 🐛 Bug Fixes

- **(check)** parse check_diff output for fix suggestions by [@jdx](https://github.com/jdx) in [#949](https://github.com/jdx/hk/pull/949)
- **(install)** use absolute commands for global hooks by [@jdx](https://github.com/jdx) in [#939](https://github.com/jdx/hk/pull/939)
- **(pre-push)** correct inverted ref filter and handle new-branch pushes by [@jdx](https://github.com/jdx) in [#932](https://github.com/jdx/hk/pull/932)
- **(run)** expose post-checkout hook variables by [@jdx](https://github.com/jdx) in [#951](https://github.com/jdx/hk/pull/951)
- **(stash)** preserve fail_on_fix output with git stash by [@jdx](https://github.com/jdx) in [#909](https://github.com/jdx/hk/pull/909)
- **(stash)** preserve staged deletions across pop_stash by [@jdx](https://github.com/jdx) in [#927](https://github.com/jdx/hk/pull/927)
- **(stash)** preserve fixer tail-line deletions in three-way merge by [@jdx](https://github.com/jdx) in [#931](https://github.com/jdx/hk/pull/931)

### 🛡️ Security

- **(ci)** add zizmor workflow for github actions security analysis by [@jdx](https://github.com/jdx) in [#925](https://github.com/jdx/hk/pull/925)

### 🔍 Other Changes

- **(ci)** remove autofix.ci workflow by [@jdx](https://github.com/jdx) in [#923](https://github.com/jdx/hk/pull/923)
- **(ci)** assert mise run render produces no diff by [@jdx](https://github.com/jdx) in [#924](https://github.com/jdx/hk/pull/924)
- **(ci)** close failing or conflicted PRs sooner by [@jdx](https://github.com/jdx) in [#936](https://github.com/jdx/hk/pull/936)
- remove pull_request_target workflow by [@jdx](https://github.com/jdx) in [#921](https://github.com/jdx/hk/pull/921)
- remove caching from publishing workflows by [@jdx](https://github.com/jdx) in [#922](https://github.com/jdx/hk/pull/922)

### 📦️ Dependency Updates

- update anthropics/claude-code-action digest to 939ae9c by [@renovate[bot]](https://github.com/renovate[bot]) in [#912](https://github.com/jdx/hk/pull/912)
- update anthropics/claude-code-action digest to 034cbdb by [@renovate[bot]](https://github.com/renovate[bot]) in [#916](https://github.com/jdx/hk/pull/916)
- update actions-rust-lang/setup-rust-toolchain digest to 46268bd by [@renovate[bot]](https://github.com/renovate[bot]) in [#915](https://github.com/jdx/hk/pull/915)
- update anthropics/claude-code-action digest to ad67978 by [@renovate[bot]](https://github.com/renovate[bot]) in [#917](https://github.com/jdx/hk/pull/917)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#918](https://github.com/jdx/hk/pull/918)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#938](https://github.com/jdx/hk/pull/938)
- update anthropics/claude-code-action action to v1.0.123 by [@renovate[bot]](https://github.com/renovate[bot]) in [#945](https://github.com/jdx/hk/pull/945)
- update zizmorcore/zizmor-action action to v0.5.4 by [@renovate[bot]](https://github.com/renovate[bot]) in [#946](https://github.com/jdx/hk/pull/946)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#947](https://github.com/jdx/hk/pull/947)

## [1.45.0](https://github.com/jdx/hk/compare/v1.44.3..v1.45.0) - 2026-05-05

### 🚀 Features

- **(builtins)** add `buildifier` format and lint built-ins by [@plx](https://github.com/plx) in [#896](https://github.com/jdx/hk/pull/896)

### 🐛 Bug Fixes

- **(step)** only auto-batch when rendered command exceeds ARG_MAX by [@jdx](https://github.com/jdx) in [#901](https://github.com/jdx/hk/pull/901)

### 📚 Documentation

- thank Namespace for GitHub Actions runner support by [@jdx](https://github.com/jdx) in [#895](https://github.com/jdx/hk/pull/895)

### 🔍 Other Changes

- **(ci)** use !cancelled() instead of always() for final job by [@jdx](https://github.com/jdx) in [#906](https://github.com/jdx/hk/pull/906)
- **(docs)** remove shrill.en.dev analytics script by [@jdx](https://github.com/jdx) in [#903](https://github.com/jdx/hk/pull/903)
- remove rust-cache from release jobs by [@jdx](https://github.com/jdx) in [#893](https://github.com/jdx/hk/pull/893)
- invert CLAUDE.md/AGENTS.md so AGENTS.md is canonical by [@jdx](https://github.com/jdx) in [#905](https://github.com/jdx/hk/pull/905)
- set dev profile debug to 1 by [@jdx](https://github.com/jdx) in [#907](https://github.com/jdx/hk/pull/907)

### 📦️ Dependency Updates

- update anthropics/claude-code-action digest to fefa07e by [@renovate[bot]](https://github.com/renovate[bot]) in [#897](https://github.com/jdx/hk/pull/897)
- update jdx/mise-action digest to 1648a78 by [@renovate[bot]](https://github.com/renovate[bot]) in [#898](https://github.com/jdx/hk/pull/898)
- update apple-actions/import-codesign-certs action to v7 by [@renovate[bot]](https://github.com/renovate[bot]) in [#900](https://github.com/jdx/hk/pull/900)
- update autofix-ci/action action to v1.3.4 by [@renovate[bot]](https://github.com/renovate[bot]) in [#899](https://github.com/jdx/hk/pull/899)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#908](https://github.com/jdx/hk/pull/908)

### New Contributors

- @plx made their first contribution in [#896](https://github.com/jdx/hk/pull/896)

## [1.44.3](https://github.com/jdx/hk/compare/v1.44.2..v1.44.3) - 2026-04-30

### 🐛 Bug Fixes

- **(hook)** do not stage fixes when fail_on_fix=true by [@jdx](https://github.com/jdx) in [#892](https://github.com/jdx/hk/pull/892)
- use site domain for plausible data-domain by [@jdx](https://github.com/jdx) in [#886](https://github.com/jdx/hk/pull/886)
- make text-mode progress output usable in CI by [@jdx](https://github.com/jdx) in [#890](https://github.com/jdx/hk/pull/890)

### 📚 Documentation

- prefix GitHub star count with ★ glyph by [@jdx](https://github.com/jdx) in [#883](https://github.com/jdx/hk/pull/883)

### 🔍 Other Changes

- **(release)** dedupe sponsor section in release notes by [@jdx](https://github.com/jdx) in [#881](https://github.com/jdx/hk/pull/881)
- switch analytics from gtm/goatcounter to plausible by [@jdx](https://github.com/jdx) in [#885](https://github.com/jdx/hk/pull/885)
- migrate to namespace.so runners by [@jdx](https://github.com/jdx) in [#891](https://github.com/jdx/hk/pull/891)

## [1.44.2](https://github.com/jdx/hk/compare/v1.44.1..v1.44.2) - 2026-04-26

### 🐛 Bug Fixes

- **(builtins)** silence pklr deprecation warnings on Builtins.pkl load by [@jdx](https://github.com/jdx) in [#880](https://github.com/jdx/hk/pull/880)
- **(ci)** serialize docs lint step by [@jdx](https://github.com/jdx) in [#874](https://github.com/jdx/hk/pull/874)
- **(config)** include main pkl path in cache fresh files by [@jdx](https://github.com/jdx) in [#879](https://github.com/jdx/hk/pull/879)
- **(docs)** stack banner message and link on mobile by [@jdx](https://github.com/jdx) in [#865](https://github.com/jdx/hk/pull/865)
- **(docs)** pin banner close button to top-right corner on mobile by [@jdx](https://github.com/jdx) in [#867](https://github.com/jdx/hk/pull/867)

### 📚 Documentation

- **(site)** show release version and github stars by [@jdx](https://github.com/jdx) in [#872](https://github.com/jdx/hk/pull/872)

### 🔍 Other Changes

- add pr-closer workflow by [@jdx](https://github.com/jdx) in [#876](https://github.com/jdx/hk/pull/876)

### 📦️ Dependency Updates

- bump communique 1.0.3 → 1.0.4 by [@jdx](https://github.com/jdx) in [#868](https://github.com/jdx/hk/pull/868)
- update anthropics/claude-code-action digest to 2da6cfa by [@renovate[bot]](https://github.com/renovate[bot]) in [#869](https://github.com/jdx/hk/pull/869)
- update anthropics/claude-code-action digest to 567fe95 by [@renovate[bot]](https://github.com/renovate[bot]) in [#870](https://github.com/jdx/hk/pull/870)
- bump communique to 1.1.2 by [@jdx](https://github.com/jdx) in [#875](https://github.com/jdx/hk/pull/875)

## [1.44.1](https://github.com/jdx/hk/compare/v1.44.0..v1.44.1) - 2026-04-24

### 🐛 Bug Fixes

- **(git)** skip untracked scan when HK_STASH_UNTRACKED=false by [@jdx](https://github.com/jdx) in [#861](https://github.com/jdx/hk/pull/861)
- **(run)** add post-commit and pre-rebase subcommands by [@jdx](https://github.com/jdx) in [#858](https://github.com/jdx/hk/pull/858)

### 📚 Documentation

- **(install)** recommend global hooks as primary setup path by [@jdx](https://github.com/jdx) in [#855](https://github.com/jdx/hk/pull/855)
- add cross-site announcement banner by [@jdx](https://github.com/jdx) in [#857](https://github.com/jdx/hk/pull/857)
- respect banner expires field by [@jdx](https://github.com/jdx) in [#862](https://github.com/jdx/hk/pull/862)

### 🔍 Other Changes

- vendor bats test helpers instead of git submodules by [@jdx](https://github.com/jdx) in [#859](https://github.com/jdx/hk/pull/859)

### 📦️ Dependency Updates

- bump communique to 1.0.3 by [@jdx](https://github.com/jdx) in [#863](https://github.com/jdx/hk/pull/863)
- update anthropics/claude-code-action digest to e58dfa5 by [@renovate[bot]](https://github.com/renovate[bot]) in [#864](https://github.com/jdx/hk/pull/864)

## [1.44.0](https://github.com/jdx/hk/compare/v1.43.0..v1.44.0) - 2026-04-23

### 🚀 Features

- **(check)** implement --plan, --why, and --json by [@jdx](https://github.com/jdx) in [#848](https://github.com/jdx/hk/pull/848)
- **(cocogitto)** add cocogitto conventional commits config to hk builtin config by [@hituzi-no-sippo](https://github.com/hituzi-no-sippo) in [#838](https://github.com/jdx/hk/pull/838)
- **(git)** support GIT_DIR/GIT_WORK_TREE for bare-repo dotfile managers by [@jdx](https://github.com/jdx) in [#847](https://github.com/jdx/hk/pull/847)
- **(install)** use Git 2.54 config-based hooks with --global support by [@jdx](https://github.com/jdx) in [#853](https://github.com/jdx/hk/pull/853)

### 🐛 Bug Fixes

- use text progress in CI by [@jdx](https://github.com/jdx) in [#845](https://github.com/jdx/hk/pull/845)

### 📚 Documentation

- generalize agent guidelines by [@jdx](https://github.com/jdx) in [#846](https://github.com/jdx/hk/pull/846)
- add releases nav and aube lock by [@jdx](https://github.com/jdx) in [#849](https://github.com/jdx/hk/pull/849)

### 🔍 Other Changes

- **(release)** append en.dev sponsor blurb to release notes by [@jdx](https://github.com/jdx) in [#854](https://github.com/jdx/hk/pull/854)
- bump communique to 1.0.1 by [@jdx](https://github.com/jdx) in [#850](https://github.com/jdx/hk/pull/850)

### 📦️ Dependency Updates

- update actions-rust-lang/setup-rust-toolchain digest to 2b1f5e9 by [@renovate[bot]](https://github.com/renovate[bot]) in [#832](https://github.com/jdx/hk/pull/832)
- update anthropics/claude-code-action digest to c3d45e8 by [@renovate[bot]](https://github.com/renovate[bot]) in [#833](https://github.com/jdx/hk/pull/833)
- update rust crate tokio to v1.52.1 by [@renovate[bot]](https://github.com/renovate[bot]) in [#834](https://github.com/jdx/hk/pull/834)
- update actions/upload-pages-artifact action to v5 by [@renovate[bot]](https://github.com/renovate[bot]) in [#835](https://github.com/jdx/hk/pull/835)
- update taiki-e/upload-rust-binary-action digest to f0d45ae by [@renovate[bot]](https://github.com/renovate[bot]) in [#839](https://github.com/jdx/hk/pull/839)
- update rust crate clx to v2 by [@renovate[bot]](https://github.com/renovate[bot]) in [#836](https://github.com/jdx/hk/pull/836)
- update anthropics/claude-code-action digest to 0d2971c by [@renovate[bot]](https://github.com/renovate[bot]) in [#841](https://github.com/jdx/hk/pull/841)
- update anthropics/claude-code-action digest to 38ec876 by [@renovate[bot]](https://github.com/renovate[bot]) in [#842](https://github.com/jdx/hk/pull/842)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#851](https://github.com/jdx/hk/pull/851)

## [1.43.0](https://github.com/jdx/hk/compare/v1.42.0..v1.43.0) - 2026-04-16

### 🚀 Features

- **(harper)** add harper-cli config to hk builtin config by [@hituzi-no-sippo](https://github.com/hituzi-no-sippo) in [#714](https://github.com/jdx/hk/pull/714)
- add {{ hook_stdin }} for pre-push stdin forwarding by [@JohanLorenzo](https://github.com/JohanLorenzo) in [#825](https://github.com/jdx/hk/pull/825)

### 🐛 Bug Fixes

- **(release)** add linux musl targets by [@jdx](https://github.com/jdx) in [#829](https://github.com/jdx/hk/pull/829)

### 🔍 Other Changes

- drop sub-crate submodules and publish hk to crates.io by [@jdx](https://github.com/jdx) in [#830](https://github.com/jdx/hk/pull/830)

### 📦️ Dependency Updates

- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#826](https://github.com/jdx/hk/pull/826)

## [1.42.0](https://github.com/jdx/hk/compare/v1.41.1..v1.42.0) - 2026-04-12

### 🚀 Features

- add {{ hook_args }} template to pass to downstream commands by [@JohanLorenzo](https://github.com/JohanLorenzo) in [#807](https://github.com/jdx/hk/pull/807)

### 🐛 Bug Fixes

- **(step)** preserve cmd.exe quoting for {{files}} on Windows by [@jdx](https://github.com/jdx) in [#824](https://github.com/jdx/hk/pull/824)

### 🛡️ Security

- **(deps)** update dependency eslint to v10 by [@renovate[bot]](https://github.com/renovate[bot]) in [#813](https://github.com/jdx/hk/pull/813)

### 📦️ Dependency Updates

- update taiki-e/upload-rust-binary-action digest to 10c1cf6 by [@renovate[bot]](https://github.com/renovate[bot]) in [#810](https://github.com/jdx/hk/pull/810)
- update nick-fields/retry action to v4 by [@renovate[bot]](https://github.com/renovate[bot]) in [#812](https://github.com/jdx/hk/pull/812)
- update anthropics/claude-code-action digest to 657fb7c by [@renovate[bot]](https://github.com/renovate[bot]) in [#809](https://github.com/jdx/hk/pull/809)
- update dependency typescript to v6 by [@renovate[bot]](https://github.com/renovate[bot]) in [#814](https://github.com/jdx/hk/pull/814)
- update rust crate demand to v2 by [@renovate[bot]](https://github.com/renovate[bot]) in [#815](https://github.com/jdx/hk/pull/815)
- update rust crate expr-lang to v1 by [@renovate[bot]](https://github.com/renovate[bot]) in [#816](https://github.com/jdx/hk/pull/816)
- update rust crate similar to v3 by [@renovate[bot]](https://github.com/renovate[bot]) in [#817](https://github.com/jdx/hk/pull/817)
- update rust crate toml to v1 by [@renovate[bot]](https://github.com/renovate[bot]) in [#820](https://github.com/jdx/hk/pull/820)
- update actions/upload-artifact digest to 043fb46 by [@renovate[bot]](https://github.com/renovate[bot]) in [#821](https://github.com/jdx/hk/pull/821)
- update anthropics/claude-code-action digest to b47fd72 by [@renovate[bot]](https://github.com/renovate[bot]) in [#822](https://github.com/jdx/hk/pull/822)

### New Contributors

- @JohanLorenzo made their first contribution in [#807](https://github.com/jdx/hk/pull/807)

## [1.41.1](https://github.com/jdx/hk/compare/v1.41.0..v1.41.1) - 2026-04-10

### 🐛 Bug Fixes

- **(hook)** remove dup output and preserve check_first diagnostics by [@nkakouros](https://github.com/nkakouros) in [#784](https://github.com/jdx/hk/pull/784)
- **(hook)** show combined output for failed steps by [@nkakouros](https://github.com/nkakouros) in [#772](https://github.com/jdx/hk/pull/772)
- **(hook)** preserve configured output_summary label on failure by [@jdx](https://github.com/jdx) in [#808](https://github.com/jdx/hk/pull/808)

### 📦️ Dependency Updates

- update rust crate pklr to 0.4.1 by [@jhult](https://github.com/jhult) in [#805](https://github.com/jdx/hk/pull/805)

### New Contributors

- @jhult made their first contribution in [#805](https://github.com/jdx/hk/pull/805)

## [1.41.0](https://github.com/jdx/hk/compare/v1.40.0..v1.41.0) - 2026-04-05

### 🚀 Features

- **(hook)** support per-worktree hooks via extensions.worktreeConfig by [@nkakouros](https://github.com/nkakouros) in [#789](https://github.com/jdx/hk/pull/789)

### 🐛 Bug Fixes

- **(builtins)** use workspace_indicator for Go package-level analysis tools by [@jdx](https://github.com/jdx) in [#803](https://github.com/jdx/hk/pull/803)
- **(config)** use XDG_CONFIG_HOME for config path instead of dirs::config_dir() by [@fukuchancat](https://github.com/fukuchancat) in [#801](https://github.com/jdx/hk/pull/801)

### 📦️ Dependency Updates

- update anthropics/claude-code-action digest to 0432df8 by [@renovate[bot]](https://github.com/renovate[bot]) in [#791](https://github.com/jdx/hk/pull/791)
- update rust crate indexmap to v2.13.1 by [@renovate[bot]](https://github.com/renovate[bot]) in [#792](https://github.com/jdx/hk/pull/792)
- update actions/configure-pages action to v6 by [@renovate[bot]](https://github.com/renovate[bot]) in [#795](https://github.com/jdx/hk/pull/795)
- update rust crate strum to 0.28 by [@renovate[bot]](https://github.com/renovate[bot]) in [#794](https://github.com/jdx/hk/pull/794)
- update actions/deploy-pages action to v5 by [@renovate[bot]](https://github.com/renovate[bot]) in [#796](https://github.com/jdx/hk/pull/796)
- update dependency globals to v17 by [@renovate[bot]](https://github.com/renovate[bot]) in [#797](https://github.com/jdx/hk/pull/797)
- update github artifact actions (major) by [@renovate[bot]](https://github.com/renovate[bot]) in [#798](https://github.com/jdx/hk/pull/798)
- update jdx/mise-action action to v4 by [@renovate[bot]](https://github.com/renovate[bot]) in [#799](https://github.com/jdx/hk/pull/799)

### New Contributors

- @fukuchancat made their first contribution in [#801](https://github.com/jdx/hk/pull/801)

## [1.40.0](https://github.com/jdx/hk/compare/v1.39.0..v1.40.0) - 2026-04-01

### 🚀 Features

- **(betterleaks)** add betterleaks config to hk builtin config by [@hituzi-no-sippo](https://github.com/hituzi-no-sippo) in [#750](https://github.com/jdx/hk/pull/750)
- **(builtins)** add google-java-format to builtins by [@timothysparg](https://github.com/timothysparg) in [#777](https://github.com/jdx/hk/pull/777)
- **(builtins)** add dclint to builtins by [@timothysparg](https://github.com/timothysparg) in [#779](https://github.com/jdx/hk/pull/779)
- **(config)** set default value for exclude to List() by [@timothysparg](https://github.com/timothysparg) in [#781](https://github.com/jdx/hk/pull/781)
- **(core)** add required field to prevent unconfigured steps from running by [@timothysparg](https://github.com/timothysparg) in [#785](https://github.com/jdx/hk/pull/785)
- **(gitleaks)** add gitleaks config to hk builtin config by [@hituzi-no-sippo](https://github.com/hituzi-no-sippo) in [#749](https://github.com/jdx/hk/pull/749)
- **(mdschema)** add mdschema config to hk builtin config by [@hituzi-no-sippo](https://github.com/hituzi-no-sippo) in [#748](https://github.com/jdx/hk/pull/748)
- **(pkl)** add pklr as opt-in pkl backend by [@jdx](https://github.com/jdx) in [#769](https://github.com/jdx/hk/pull/769)
- add pklr as opt-in pkl backend by [@jdx](https://github.com/jdx) in [#768](https://github.com/jdx/hk/pull/768)

### 🐛 Bug Fixes

- **(docs)** replace invalid /latest/ pkl package URIs with versioned format by [@jdx](https://github.com/jdx) in [#770](https://github.com/jdx/hk/pull/770)
- **(stage)** do not stage pre-existing untracked files by [@jdx](https://github.com/jdx) in [#788](https://github.com/jdx/hk/pull/788)

### 📚 Documentation

- add benchmarks page and reproducible benchmark suite by [@jdx](https://github.com/jdx) in [#766](https://github.com/jdx/hk/pull/766)
- add recommended setup section to mise integration by [@timothysparg](https://github.com/timothysparg) in [#780](https://github.com/jdx/hk/pull/780)

### 📦️ Dependency Updates

- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#762](https://github.com/jdx/hk/pull/762)
- update rust crate pklr to 0.4 by [@renovate[bot]](https://github.com/renovate[bot]) in [#776](https://github.com/jdx/hk/pull/776)
- update apple-actions/import-codesign-certs digest to fe74d46 by [@renovate[bot]](https://github.com/renovate[bot]) in [#774](https://github.com/jdx/hk/pull/774)
- update anthropics/claude-code-action digest to 094bd24 by [@renovate[bot]](https://github.com/renovate[bot]) in [#773](https://github.com/jdx/hk/pull/773)
- update taiki-e/upload-rust-binary-action digest to 0e34102 by [@renovate[bot]](https://github.com/renovate[bot]) in [#775](https://github.com/jdx/hk/pull/775)
- bump usage to 3.2.0 and pkl to 0.31.1, add windows platforms by [@jdx](https://github.com/jdx) in [#787](https://github.com/jdx/hk/pull/787)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#786](https://github.com/jdx/hk/pull/786)

### New Contributors

- @timothysparg made their first contribution in [#781](https://github.com/jdx/hk/pull/781)

## [1.39.0](https://github.com/jdx/hk/compare/v1.38.0..v1.39.0) - 2026-03-22

### 🚀 Features

- **(config)** support HK_PKL_CA_CERTIFICATES env var for corporate proxies by [@jdx](https://github.com/jdx) in [#760](https://github.com/jdx/hk/pull/760)
- **(contextlint)** add contextlint config to hk builtin config by [@hituzi-no-sippo](https://github.com/hituzi-no-sippo) in [#747](https://github.com/jdx/hk/pull/747)
- **(javascript)** add knip config to hk builtin config by [@hituzi-no-sippo](https://github.com/hituzi-no-sippo) in [#713](https://github.com/jdx/hk/pull/713)
- **(just_format)** init by [@matdibu](https://github.com/matdibu) in [#729](https://github.com/jdx/hk/pull/729)

### 🐛 Bug Fixes

- **(builtins)** make nixfmt no-op on Windows by [@azais-corentin](https://github.com/azais-corentin) in [#741](https://github.com/jdx/hk/pull/741)
- **(config)** preserve regex _type field in cached config JSON by [@jdx](https://github.com/jdx) in [#740](https://github.com/jdx/hk/pull/740)
- **(hook)** resolve commit message file path in git worktrees by [@jdx](https://github.com/jdx) in [#761](https://github.com/jdx/hk/pull/761)
- **(stash)** preserve binary files during stash/unstash cycle by [@jdx](https://github.com/jdx) in [#759](https://github.com/jdx/hk/pull/759)
- **(step)** apply batch splitting within workspace jobs by [@jdx](https://github.com/jdx) in [#757](https://github.com/jdx/hk/pull/757)
- **(util)** strip carriage returns in trailing-whitespace --fix by [@jdx](https://github.com/jdx) in [#758](https://github.com/jdx/hk/pull/758)

### 🔍 Other Changes

- updated mise lockfile by [@jdx](https://github.com/jdx) in [627fb85](https://github.com/jdx/hk/commit/627fb85362dbd4651a1fb22bd21f3ee3564f39d4)

### 📦️ Dependency Updates

- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#727](https://github.com/jdx/hk/pull/727)
- update anthropics/claude-code-action digest to 5d0cc74 by [@renovate[bot]](https://github.com/renovate[bot]) in [#732](https://github.com/jdx/hk/pull/732)
- update taiki-e/upload-rust-binary-action digest to 381995c by [@renovate[bot]](https://github.com/renovate[bot]) in [#735](https://github.com/jdx/hk/pull/735)
- update jdx/mise-action digest to 5228313 by [@renovate[bot]](https://github.com/renovate[bot]) in [#733](https://github.com/jdx/hk/pull/733)
- update rust crate once_cell to v1.21.4 by [@renovate[bot]](https://github.com/renovate[bot]) in [#736](https://github.com/jdx/hk/pull/736)
- update rust crate clap to v4.6.0 by [@renovate[bot]](https://github.com/renovate[bot]) in [#737](https://github.com/jdx/hk/pull/737)
- update swatinem/rust-cache digest to e18b497 by [@renovate[bot]](https://github.com/renovate[bot]) in [#734](https://github.com/jdx/hk/pull/734)
- update rust crate tempfile to v3.27.0 by [@renovate[bot]](https://github.com/renovate[bot]) in [#738](https://github.com/jdx/hk/pull/738)
- update rust crate expr-lang to 0.4.0 by [@renovate[bot]](https://github.com/renovate[bot]) in [#739](https://github.com/jdx/hk/pull/739)
- update anthropics/claude-code-action digest to df37d2f by [@renovate[bot]](https://github.com/renovate[bot]) in [#753](https://github.com/jdx/hk/pull/753)
- update actions-rust-lang/setup-rust-toolchain digest to 150fca8 by [@renovate[bot]](https://github.com/renovate[bot]) in [#752](https://github.com/jdx/hk/pull/752)

### New Contributors

- @azais-corentin made their first contribution in [#741](https://github.com/jdx/hk/pull/741)

## [1.38.0](https://github.com/jdx/hk/compare/v1.37.0..v1.38.0) - 2026-03-07

### 🚀 Features

- **(hook)** add `fail_on_fix` option by [@jdx](https://github.com/jdx) in [#725](https://github.com/jdx/hk/pull/725)

### 🐛 Bug Fixes

- **(builtins)** remove redundant check/check_diff from builtins by [@nkakouros](https://github.com/nkakouros) in [#726](https://github.com/jdx/hk/pull/726)

### 📦️ Dependency Updates

- update anthropics/claude-code-action digest to 26ec041 by [@renovate[bot]](https://github.com/renovate[bot]) in [#720](https://github.com/jdx/hk/pull/720)
- update jdx/mise-action digest to e79ddf6 by [@renovate[bot]](https://github.com/renovate[bot]) in [#721](https://github.com/jdx/hk/pull/721)
- update actions-rust-lang/setup-rust-toolchain digest to a0b538f by [@renovate[bot]](https://github.com/renovate[bot]) in [#719](https://github.com/jdx/hk/pull/719)
- update rust crate tokio to v1.50.0 by [@renovate[bot]](https://github.com/renovate[bot]) in [#722](https://github.com/jdx/hk/pull/722)

## [1.37.0](https://github.com/jdx/hk/compare/v1.36.0..v1.37.0) - 2026-03-03

### 🚀 Features

- **(hook)** add env support to hooks by [@jdx](https://github.com/jdx) in [#709](https://github.com/jdx/hk/pull/709)
- parse Go-style diffs by [@jdx](https://github.com/jdx) in [#704](https://github.com/jdx/hk/pull/704)

### 🐛 Bug Fixes

- **(builtins)** strip extra trailing newlines in end-of-file-fixer by [@jdx](https://github.com/jdx) in [#708](https://github.com/jdx/hk/pull/708)
- **(docs)** correctly document what --all is about by [@nkakouros](https://github.com/nkakouros) in [#715](https://github.com/jdx/hk/pull/715)
- **(git)** exclude untracked files from unstaged_files set by [@nkakouros](https://github.com/nkakouros) in [#716](https://github.com/jdx/hk/pull/716)
- **(hkrc)** config format and load order by [@ivy](https://github.com/ivy) in [#710](https://github.com/jdx/hk/pull/710)
- **(release)** write release notes to file instead of capturing stdout by [@jdx](https://github.com/jdx) in [#688](https://github.com/jdx/hk/pull/688)
- **(release)** make release notes editorialization non-blocking by [@jdx](https://github.com/jdx) in [#690](https://github.com/jdx/hk/pull/690)
- **(step)** gate check_diff forced check_first on Fix mode only by [@nkakouros](https://github.com/nkakouros) in [#717](https://github.com/jdx/hk/pull/717)

### 📚 Documentation

- **(shanty)** add audio player with sea shanty recording by [@jdx](https://github.com/jdx) in [67a25ad](https://github.com/jdx/hk/commit/67a25ad5e4c8d618853cb4ff0c0acd4426de49f9)
- document config file search paths by [@ivy](https://github.com/ivy) in [#701](https://github.com/jdx/hk/pull/701)
- require AI disclosure on GitHub comments by [@jdx](https://github.com/jdx) in [#703](https://github.com/jdx/hk/pull/703)

### 🔍 Other Changes

- replace gen-release-notes script with communique by [@jdx](https://github.com/jdx) in [#700](https://github.com/jdx/hk/pull/700)
- add autofix.ci workflow by [@jdx](https://github.com/jdx) in [#705](https://github.com/jdx/hk/pull/705)

### 📦️ Dependency Updates

- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#686](https://github.com/jdx/hk/pull/686)
- update taiki-e/upload-rust-binary-action digest to f391289 by [@renovate[bot]](https://github.com/renovate[bot]) in [#692](https://github.com/jdx/hk/pull/692)
- update anthropics/claude-code-action digest to c22f7c3 by [@renovate[bot]](https://github.com/renovate[bot]) in [#691](https://github.com/jdx/hk/pull/691)
- update rust crate libc to v0.2.181 by [@renovate[bot]](https://github.com/renovate[bot]) in [#694](https://github.com/jdx/hk/pull/694)
- update rust crate clap to v4.5.58 by [@renovate[bot]](https://github.com/renovate[bot]) in [#693](https://github.com/jdx/hk/pull/693)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#695](https://github.com/jdx/hk/pull/695)
- update anthropics/claude-code-action digest to edd85d6 by [@renovate[bot]](https://github.com/renovate[bot]) in [#698](https://github.com/jdx/hk/pull/698)
- update rust crate clap to v4.5.60 by [@renovate[bot]](https://github.com/renovate[bot]) in [#699](https://github.com/jdx/hk/pull/699)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#702](https://github.com/jdx/hk/pull/702)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#711](https://github.com/jdx/hk/pull/711)

### New Contributors

- @ivy made their first contribution in [#710](https://github.com/jdx/hk/pull/710)
- @nkakouros made their first contribution in [#715](https://github.com/jdx/hk/pull/715)

## [1.36.0](https://github.com/jdx/hk/compare/v1.35.0..v1.36.0) - 2026-02-09

### 🚀 Features

- **(cmake_format)** init by [@matdibu](https://github.com/matdibu) in [#672](https://github.com/jdx/hk/pull/672)
- **(deadnix)** init by [@matdibu](https://github.com/matdibu) in [#670](https://github.com/jdx/hk/pull/670)
- **(hclfmt)** init by [@matdibu](https://github.com/matdibu) in [#675](https://github.com/jdx/hk/pull/675)
- **(nil)** init by [@matdibu](https://github.com/matdibu) in [#669](https://github.com/jdx/hk/pull/669)
- **(nixf_diagnose)** init by [@matdibu](https://github.com/matdibu) in [#671](https://github.com/jdx/hk/pull/671)
- **(ruff_format)** use `--quiet` by [@matdibu](https://github.com/matdibu) in [#667](https://github.com/jdx/hk/pull/667)
- **(tombi)** use `--quiet` by [@matdibu](https://github.com/matdibu) in [#676](https://github.com/jdx/hk/pull/676)
- add ty builtin by [@joonas](https://github.com/joonas) in [#566](https://github.com/jdx/hk/pull/566)
- add --pr shortcut flag for checking PR-changed files by [@jdx](https://github.com/jdx) in [#660](https://github.com/jdx/hk/pull/660)
- add tmpdir step test option by [@thejcannon](https://github.com/thejcannon) in [#663](https://github.com/jdx/hk/pull/663)

### 🐛 Bug Fixes

- **(bultins)** respect typos exclusions with --force-exclude by [@CallumKerson](https://github.com/CallumKerson) in [#659](https://github.com/jdx/hk/pull/659)
- **(docs)** escape angle brackets in --pr flag description by [@jdx](https://github.com/jdx) in [#666](https://github.com/jdx/hk/pull/666)
- **(docs)** use valid <br> tags instead of </br> in sea shanty by [@jdx](https://github.com/jdx) in [12e17f8](https://github.com/jdx/hk/commit/12e17f85a8a13ea67d1e7d0f2ea03f25e7db390d)
- **(go_fumpt)** comment out broken check by [@matdibu](https://github.com/matdibu) in [#668](https://github.com/jdx/hk/pull/668)
- **(yamllint)** enable strict mode by [@matdibu](https://github.com/matdibu) in [#673](https://github.com/jdx/hk/pull/673)
- respect ignore when recursing by [@thejcannon](https://github.com/thejcannon) in [#661](https://github.com/jdx/hk/pull/661)
- Deduplicate files in check-case-conflict to prevent false positives by [@safinn](https://github.com/safinn) in [#678](https://github.com/jdx/hk/pull/678)
- Fix building of nix flake wiwth the inclusion of git subomdules by [@jeffutter](https://github.com/jeffutter) in [#681](https://github.com/jdx/hk/pull/681)

### 🛡️ Security

- add tone calibration to release notes prompt by [@jdx](https://github.com/jdx) in [#679](https://github.com/jdx/hk/pull/679)
- add opengraph meta tags by [@jdx](https://github.com/jdx) in [#685](https://github.com/jdx/hk/pull/685)

### 🔍 Other Changes

- Use tmpdir for the tests by [@thejcannon](https://github.com/thejcannon) in [#677](https://github.com/jdx/hk/pull/677)

### 📦️ Dependency Updates

- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#658](https://github.com/jdx/hk/pull/658)
- update anthropics/claude-code-action digest to b113f49 by [@renovate[bot]](https://github.com/renovate[bot]) in [#684](https://github.com/jdx/hk/pull/684)
- update actions/checkout digest to de0fac2 by [@renovate[bot]](https://github.com/renovate[bot]) in [#683](https://github.com/jdx/hk/pull/683)

### New Contributors

- @jeffutter made their first contribution in [#681](https://github.com/jdx/hk/pull/681)
- @matdibu made their first contribution in [#673](https://github.com/jdx/hk/pull/673)
- @safinn made their first contribution in [#678](https://github.com/jdx/hk/pull/678)
- @CallumKerson made their first contribution in [#659](https://github.com/jdx/hk/pull/659)

## [1.35.0](https://github.com/jdx/hk/compare/v1.34.0..v1.35.0) - 2026-02-01

### 🚀 Features

- **(init)** add auto-detection and interactive mode by [@jdx](https://github.com/jdx) in [#656](https://github.com/jdx/hk/pull/656)
- **(stash)** use haiku names for stash patch backups by [@jdx](https://github.com/jdx) in [#655](https://github.com/jdx/hk/pull/655)
- add git worktree support by [@jdx](https://github.com/jdx) in [#651](https://github.com/jdx/hk/pull/651)
- add "did you mean?" suggestions for typos by [@jdx](https://github.com/jdx) in [#654](https://github.com/jdx/hk/pull/654)

### 🚜 Refactor

- use xx utilities and drop unused dependencies by [@jdx](https://github.com/jdx) in [#653](https://github.com/jdx/hk/pull/653)

## [1.34.0](https://github.com/jdx/hk/compare/v1.33.0..v1.34.0) - 2026-01-27

### 🚀 Features

- add Windows CI testing and improve Windows support by [@jdx](https://github.com/jdx) in [#648](https://github.com/jdx/hk/pull/648)

### 🐛 Bug Fixes

- use system CA certificates for HTTPS requests by [@lobaorn-bitso](https://github.com/lobaorn-bitso) in [#650](https://github.com/jdx/hk/pull/650)

### 📚 Documentation

- clarify fix type is for CLI bugs only by [@jdx](https://github.com/jdx) in [#649](https://github.com/jdx/hk/pull/649)

### New Contributors

- @lobaorn-bitso made their first contribution in [#650](https://github.com/jdx/hk/pull/650)

## [1.33.0](https://github.com/jdx/hk/compare/v1.32.0..v1.33.0) - 2026-01-26

### 🚀 Features

- add LLM-generated creative release titles by [@jdx](https://github.com/jdx) in [#624](https://github.com/jdx/hk/pull/624)
- add `hook` and `step` tera contexts by [@thejcannon](https://github.com/thejcannon) in [#645](https://github.com/jdx/hk/pull/645)
- Add `step_condition` by [@thejcannon](https://github.com/thejcannon) in [#644](https://github.com/jdx/hk/pull/644)

### 🐛 Bug Fixes

- strip LLM preamble from generated release notes by [@jdx](https://github.com/jdx) in [#618](https://github.com/jdx/hk/pull/618)
- start the job progress hidden by [@thejcannon](https://github.com/thejcannon) in [#631](https://github.com/jdx/hk/pull/631)
- default stage to <JOB_FILES> for fix steps by [@chadxz](https://github.com/chadxz) in [#632](https://github.com/jdx/hk/pull/632)
- remove verbose output from taplo by [@vmeurisse](https://github.com/vmeurisse) in [#364](https://github.com/jdx/hk/pull/364)
- shfmt should use `--apply-ignore` by [@thejcannon](https://github.com/thejcannon) in [#643](https://github.com/jdx/hk/pull/643)
- Tell biome not to error on unmatched files by [@thejcannon](https://github.com/thejcannon) in [#641](https://github.com/jdx/hk/pull/641)
- don't thank @jdx in LLM-generated release notes by [@jdx](https://github.com/jdx) in [#646](https://github.com/jdx/hk/pull/646)

### 🚜 Refactor

- Add `before`/`after` variables to `ruff_format.pkl` tests by [@thejcannon](https://github.com/thejcannon) in [#623](https://github.com/jdx/hk/pull/623)
- test expectations into helpers by [@thejcannon](https://github.com/thejcannon) in [#625](https://github.com/jdx/hk/pull/625)
- Remove dead code in `markdownlint` tests by [@thejcannon](https://github.com/thejcannon) in [#642](https://github.com/jdx/hk/pull/642)

### 📚 Documentation

- improve CLAUDE.md with workspace structure and testing info by [@jdx](https://github.com/jdx) in [#621](https://github.com/jdx/hk/pull/621)
- Add linebreaks to shanty by [@thejcannon](https://github.com/thejcannon) in [#626](https://github.com/jdx/hk/pull/626)
- Fix `condition` docstring to use `exec` by [@thejcannon](https://github.com/thejcannon) in [#630](https://github.com/jdx/hk/pull/630)
- add conventional commit guidance to CLAUDE.md by [@jdx](https://github.com/jdx) in [4d59edf](https://github.com/jdx/hk/commit/4d59edf9f7c91177e007123d96e69888cff90d57)

### 🧪 Testing

- markdownlint builtin by [@thejcannon](https://github.com/thejcannon) in [#628](https://github.com/jdx/hk/pull/628)
- gofmt by [@thejcannon](https://github.com/thejcannon) in [#603](https://github.com/jdx/hk/pull/603)

### 🔍 Other Changes

- improve release title format for robustness by [@jdx](https://github.com/jdx) in [#639](https://github.com/jdx/hk/pull/639)

### 📦️ Dependency Updates

- update jdx/mise-action digest to 6d1e696 by [@renovate[bot]](https://github.com/renovate[bot]) in [#634](https://github.com/jdx/hk/pull/634)
- update anthropics/claude-code-action digest to 8341a56 by [@renovate[bot]](https://github.com/renovate[bot]) in [#633](https://github.com/jdx/hk/pull/633)
- update actions/checkout action to v6 by [@renovate[bot]](https://github.com/renovate[bot]) in [#635](https://github.com/jdx/hk/pull/635)
- update apple-actions/import-codesign-certs action to v6 by [@renovate[bot]](https://github.com/renovate[bot]) in [#636](https://github.com/jdx/hk/pull/636)

### New Contributors

- @vmeurisse made their first contribution in [#364](https://github.com/jdx/hk/pull/364)
- @chadxz made their first contribution in [#632](https://github.com/jdx/hk/pull/632)

## [1.32.0](https://github.com/jdx/hk/compare/v1.31.0..v1.32.0) - 2026-01-19

### 🚀 Features

- **(docs)** add nautical theme to feature cards by [@jdx](https://github.com/jdx) in [#617](https://github.com/jdx/hk/pull/617)

### 🐛 Bug Fixes

- skip config loading for completion/usage/version commands by [@jdx](https://github.com/jdx) in [#615](https://github.com/jdx/hk/pull/615)
- install Claude Code CLI in release workflow by [@jdx](https://github.com/jdx) in [#614](https://github.com/jdx/hk/pull/614)

### 📚 Documentation

- update branding with new logo and electric blue theme by [@jdx](https://github.com/jdx) in [#616](https://github.com/jdx/hk/pull/616)

## [1.31.0](https://github.com/jdx/hk/compare/v1.30.0..v1.31.0) - 2026-01-19

### 🚀 Features

- **(asciidoctor)** add asciidoctor config to hk builtin config by [@hituzi-no-sippo](https://github.com/hituzi-no-sippo) in [#604](https://github.com/jdx/hk/pull/604)

### 🐛 Bug Fixes

- glob syntax for linters in getting_started.md by [@makp0](https://github.com/makp0) in [#593](https://github.com/jdx/hk/pull/593)
- docs builtins generation by [@makp0](https://github.com/makp0) in [#606](https://github.com/jdx/hk/pull/606)
- make pkl:dist task executable by [@joonas](https://github.com/joonas) in [#607](https://github.com/jdx/hk/pull/607)
- prevent docs build from silently failing when pkl:gen is skipped by [@jdx](https://github.com/jdx) in [#609](https://github.com/jdx/hk/pull/609)
- add ci-nogit to final job dependencies by [@jdx](https://github.com/jdx) in [#611](https://github.com/jdx/hk/pull/611)
- update claude CLI model and add bypassPermissions by [@jdx](https://github.com/jdx) in [#612](https://github.com/jdx/hk/pull/612)

### 🚜 Refactor

- break up step.rs into modular components by [@jdx](https://github.com/jdx) in [#610](https://github.com/jdx/hk/pull/610)
- move LLM release notes to GitHub release workflow by [@jdx](https://github.com/jdx) in [#608](https://github.com/jdx/hk/pull/608)

### New Contributors

- @makp0 made their first contribution in [#606](https://github.com/jdx/hk/pull/606)

## [1.30.0](https://github.com/jdx/hk/compare/v1.29.0..v1.30.0) - 2026-01-17

### 🚀 Features

- **(rubocop)** add check_list_files command to rubocop builtin by [@hituzi-no-sippo](https://github.com/hituzi-no-sippo) in [#597](https://github.com/jdx/hk/pull/597)
- Give `fix-smart-quotes` util `check_list_files` capabilities by [@thejcannon](https://github.com/thejcannon) in [#584](https://github.com/jdx/hk/pull/584)
- Add `check_diff` to some `hk util`s by [@thejcannon](https://github.com/thejcannon) in [#583](https://github.com/jdx/hk/pull/583)
- Add `check_diff` to `fix-smart-quotes` by [@thejcannon](https://github.com/thejcannon) in [#585](https://github.com/jdx/hk/pull/585)
- Add diff capabilities to BOM util by [@thejcannon](https://github.com/thejcannon) in [#600](https://github.com/jdx/hk/pull/600)

### 🐛 Bug Fixes

- **(rubocop)** add `--force-exclusion` flag to respect RuboCop config excludes by [@hituzi-no-sippo](https://github.com/hituzi-no-sippo) in [#574](https://github.com/jdx/hk/pull/574)
- Unset `HK_LIBGIT2` in `nogit` bats tests by [@thejcannon](https://github.com/thejcannon) in [#589](https://github.com/jdx/hk/pull/589)
- test:bats arg handling by [@thejcannon](https://github.com/thejcannon) in [#592](https://github.com/jdx/hk/pull/592)
- Format the generated pkl file by [@thejcannon](https://github.com/thejcannon) in [#594](https://github.com/jdx/hk/pull/594)
- make hook `exclude` strip leading `./` by [@thejcannon](https://github.com/thejcannon) in [#598](https://github.com/jdx/hk/pull/598)

### 🚜 Refactor

- Move completely to `mise-tasks` tasks by [@thejcannon](https://github.com/thejcannon) in [#588](https://github.com/jdx/hk/pull/588)
- Make `pkl/` taskdir by [@thejcannon](https://github.com/thejcannon) in [#590](https://github.com/jdx/hk/pull/590)
- Generate `pkl/Builtins.pkl` from the builtins by [@thejcannon](https://github.com/thejcannon) in [#591](https://github.com/jdx/hk/pull/591)
- Change to a single `byte_order_marker` builtin by [@thejcannon](https://github.com/thejcannon) in [#595](https://github.com/jdx/hk/pull/595)
- Combine both BOM rust files into one by [@thejcannon](https://github.com/thejcannon) in [#596](https://github.com/jdx/hk/pull/596)
- Render `test_runner` file keys once by [@thejcannon](https://github.com/thejcannon) in [#581](https://github.com/jdx/hk/pull/581)

### 🧪 Testing

- Add support for tests in subdir of `test/` by [@thejcannon](https://github.com/thejcannon) in [#587](https://github.com/jdx/hk/pull/587)
- Add tests to `biome` builtin by [@thejcannon](https://github.com/thejcannon) in [#599](https://github.com/jdx/hk/pull/599)

### 🔍 Other Changes

- skip release-plz workflow on forks by [@joonas](https://github.com/joonas) in [#575](https://github.com/jdx/hk/pull/575)
- (re)sort entries in Builtins.pkl by [@muzimuzhi](https://github.com/muzimuzhi) in [#580](https://github.com/jdx/hk/pull/580)

### 📦️ Dependency Updates

- update anthropics/claude-code-action digest to 1b8ee3b by [@renovate[bot]](https://github.com/renovate[bot]) in [#578](https://github.com/jdx/hk/pull/578)
- update rust crate libc to v0.2.180 by [@renovate[bot]](https://github.com/renovate[bot]) in [#579](https://github.com/jdx/hk/pull/579)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#586](https://github.com/jdx/hk/pull/586)

## [1.29.0](https://github.com/jdx/hk/compare/v1.28.0..v1.29.0) - 2026-01-06

### 🚀 Features

- **(ghalint)** add ghalint config to hk builtin config by [@hituzi-no-sippo](https://github.com/hituzi-no-sippo) in [#551](https://github.com/jdx/hk/pull/551)
- **(pinact)** add pinact config to hk builtin config by [@hituzi-no-sippo](https://github.com/hituzi-no-sippo) in [#552](https://github.com/jdx/hk/pull/552)
- **(pkl)** add pkl file type by [@hituzi-no-sippo](https://github.com/hituzi-no-sippo) in [#571](https://github.com/jdx/hk/pull/571)
- **(stylua)** use check_diff instead of check command by [@hituzi-no-sippo](https://github.com/hituzi-no-sippo) in [#563](https://github.com/jdx/hk/pull/563)
- **(vale)** add vale config to hk builtin config by [@hituzi-no-sippo](https://github.com/hituzi-no-sippo) in [#554](https://github.com/jdx/hk/pull/554)
- **(zizmor)** add zizmor config to hk builtin config by [@hituzi-no-sippo](https://github.com/hituzi-no-sippo) in [#550](https://github.com/jdx/hk/pull/550)
- add rumdl config to hk builtin config by [@hituzi-no-sippo](https://github.com/hituzi-no-sippo) in [#541](https://github.com/jdx/hk/pull/541)
- add selene config to hk builtin config by [@hituzi-no-sippo](https://github.com/hituzi-no-sippo) in [#544](https://github.com/jdx/hk/pull/544)
- Add `fix` to `cargo_check` builtin (running `cargo fix`) by [@thejcannon](https://github.com/thejcannon) in [#555](https://github.com/jdx/hk/pull/555)
- Lua file type support by [@hituzi-no-sippo](https://github.com/hituzi-no-sippo) in [#558](https://github.com/jdx/hk/pull/558)
- add editorconfig-checker config to hk builtin config by [@hituzi-no-sippo](https://github.com/hituzi-no-sippo) in [#557](https://github.com/jdx/hk/pull/557)
- add ryl config to hk builtin config by [@hituzi-no-sippo](https://github.com/hituzi-no-sippo) in [#543](https://github.com/jdx/hk/pull/543)
- add buf_format builtin using buf cli by [@joonas](https://github.com/joonas) in [#565](https://github.com/jdx/hk/pull/565)
- add buf_lint builtin using buf cli by [@joonas](https://github.com/joonas) in [#562](https://github.com/jdx/hk/pull/562)
- apply check_diff output directly using git apply by [@jdx](https://github.com/jdx) in [#561](https://github.com/jdx/hk/pull/561)

### 🐛 Bug Fixes

- **(ci)** pre-install nightly toolchain for cargo_check tests by [@joonas](https://github.com/joonas) in [#567](https://github.com/jdx/hk/pull/567)
- **(rubocop)** fix rubocop fix command by [@hituzi-no-sippo](https://github.com/hituzi-no-sippo) in [#572](https://github.com/jdx/hk/pull/572)
- Fix the `jq` builtin by [@thejcannon](https://github.com/thejcannon) in [#533](https://github.com/jdx/hk/pull/533)
- Fix the `rg` command in the tasks by [@thejcannon](https://github.com/thejcannon) in [#534](https://github.com/jdx/hk/pull/534)
- Make `settings.toml` and `Config.pkl` agree on keys by [@thejcannon](https://github.com/thejcannon) in [#539](https://github.com/jdx/hk/pull/539)
- Add `check_list_files` to `cargo_fmt` builtin by [@thejcannon](https://github.com/thejcannon) in [#542](https://github.com/jdx/hk/pull/542)
- Remove `jq`'s `check` command by [@thejcannon](https://github.com/thejcannon) in [#549](https://github.com/jdx/hk/pull/549)

### 🚜 Refactor

- **(ruby)** use types instead of glob for Ruby builtins by [@hituzi-no-sippo](https://github.com/hituzi-no-sippo) in [#564](https://github.com/jdx/hk/pull/564)
- Simplify RunType/CheckType by [@thejcannon](https://github.com/thejcannon) in [#547](https://github.com/jdx/hk/pull/547)

### 📚 Documentation

- **(config)** fix indentations in `workspace_indicator` example by [@hituzi-no-sippo](https://github.com/hituzi-no-sippo) in [#573](https://github.com/jdx/hk/pull/573)

### 🧪 Testing

- Add `actionlint` test by [@thejcannon](https://github.com/thejcannon) in [#537](https://github.com/jdx/hk/pull/537)
- shfmt by [@thejcannon](https://github.com/thejcannon) in [#538](https://github.com/jdx/hk/pull/538)
- Clean up some `check_` builtin tests by [@thejcannon](https://github.com/thejcannon) in [#536](https://github.com/jdx/hk/pull/536)
- Test `rustfmt` and `cargo_format` by [@thejcannon](https://github.com/thejcannon) in [#540](https://github.com/jdx/hk/pull/540)
- Add tests to the mypy builtin by [@thejcannon](https://github.com/thejcannon) in [#560](https://github.com/jdx/hk/pull/560)
- Add tests to the isort builtin by [@thejcannon](https://github.com/thejcannon) in [#559](https://github.com/jdx/hk/pull/559)

### 📦️ Dependency Updates

- update anthropics/claude-code-action digest to 7145c3e by [@renovate[bot]](https://github.com/renovate[bot]) in [#545](https://github.com/jdx/hk/pull/545)
- update rust crate serde_json to v1.0.147 by [@renovate[bot]](https://github.com/renovate[bot]) in [#546](https://github.com/jdx/hk/pull/546)
- update rust crate serde_json to v1.0.148 by [@renovate[bot]](https://github.com/renovate[bot]) in [#569](https://github.com/jdx/hk/pull/569)
- update rust crate tracing to v0.1.44 by [@renovate[bot]](https://github.com/renovate[bot]) in [#570](https://github.com/jdx/hk/pull/570)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#553](https://github.com/jdx/hk/pull/553)

## [1.28.0](https://github.com/jdx/hk/compare/v1.27.0..v1.28.0) - 2025-12-18

### 🚀 Features

- Cache config based on xtive imports by [@thejcannon](https://github.com/thejcannon) in [#531](https://github.com/jdx/hk/pull/531)

### 🐛 Bug Fixes

- **(yq)** implement proper format checking with diff by [@thejcannon](https://github.com/thejcannon) in [#507](https://github.com/jdx/hk/pull/507)
- `hk test` now works with `workspace_indicator` by [@thejcannon](https://github.com/thejcannon) in [#532](https://github.com/jdx/hk/pull/532)

### 🚜 Refactor

- Simplify Config.pkl (namely Regex stuff) and deprecate `Types.pkl` by [@thejcannon](https://github.com/thejcannon) in [#517](https://github.com/jdx/hk/pull/517)
- Clean up some yaml-related stuff by [@thejcannon](https://github.com/thejcannon) in [#519](https://github.com/jdx/hk/pull/519)
- Reformat `pkl` (with `pkl format`) by [@thejcannon](https://github.com/thejcannon) in [#518](https://github.com/jdx/hk/pull/518)

### 📚 Documentation

- fix a missing quote by [@muzimuzhi](https://github.com/muzimuzhi) in [#520](https://github.com/jdx/hk/pull/520)

### 🧪 Testing

- hadolint by [@thejcannon](https://github.com/thejcannon) in [#522](https://github.com/jdx/hk/pull/522)
- Test swiftlint Builtin by [@thejcannon](https://github.com/thejcannon) in [#521](https://github.com/jdx/hk/pull/521)
- Test stylelint Builtin by [@thejcannon](https://github.com/thejcannon) in [#523](https://github.com/jdx/hk/pull/523)
- Introduce a `TestMaker` helper, and use it for test-a-palooza by [@thejcannon](https://github.com/thejcannon) in [#528](https://github.com/jdx/hk/pull/528)
- Test shellcheck in builtin by [@thejcannon](https://github.com/thejcannon) in [#530](https://github.com/jdx/hk/pull/530)
- Split bats testing into 3 (git vs nogit) by [@thejcannon](https://github.com/thejcannon) in [#529](https://github.com/jdx/hk/pull/529)

### 📦️ Dependency Updates

- update anthropics/claude-code-action digest to f0c8eb2 by [@renovate[bot]](https://github.com/renovate[bot]) in [#513](https://github.com/jdx/hk/pull/513)
- update rust crate codegen to 0.3 by [@renovate[bot]](https://github.com/renovate[bot]) in [#514](https://github.com/jdx/hk/pull/514)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#526](https://github.com/jdx/hk/pull/526)

### New Contributors

- @muzimuzhi made their first contribution in [#520](https://github.com/jdx/hk/pull/520)

## [1.27.0](https://github.com/jdx/hk/compare/v1.26.0..v1.27.0) - 2025-12-12

### 🚀 Features

- **(lychee)** new builtin by [@scop](https://github.com/scop) in [#510](https://github.com/jdx/hk/pull/510)
- **(tombi)** add tombi config to hk builtin config by [@hituzi-no-sippo](https://github.com/hituzi-no-sippo) in [#511](https://github.com/jdx/hk/pull/511)
- Apply the step glob to the test files fallback by [@thejcannon](https://github.com/thejcannon) in [#498](https://github.com/jdx/hk/pull/498)
- Support `hk.local.pkl` by [@thejcannon](https://github.com/thejcannon) in [#504](https://github.com/jdx/hk/pull/504)
- add yamlfmt config to hk builtin config by [@hituzi-no-sippo](https://github.com/hituzi-no-sippo) in [#505](https://github.com/jdx/hk/pull/505)
- add `HK_PKL_HTTP_REWRITE` envvar by [@thejcannon](https://github.com/thejcannon) in [#512](https://github.com/jdx/hk/pull/512)

### 🐛 Bug Fixes

- **(builtins)** use `stage = "<JOB_FILES>"` for fix_smart_quotes builtin by [@joonas](https://github.com/joonas) in [#503](https://github.com/jdx/hk/pull/503)
- add new mise builtin to Builtins.pkl by [@hisaac](https://github.com/hisaac) in [#492](https://github.com/jdx/hk/pull/492)
- preserve file permissions in fix-smart-quotes util by [@joonas](https://github.com/joonas) in [#506](https://github.com/jdx/hk/pull/506)

### 🚜 Refactor

- Turn on `taplo-format` by [@thejcannon](https://github.com/thejcannon) in [#501](https://github.com/jdx/hk/pull/501)

### 📚 Documentation

- Generate config docs from the pkl by [@thejcannon](https://github.com/thejcannon) in [#499](https://github.com/jdx/hk/pull/499)

### 🧪 Testing

- Move `ruff` to tool stub and fix up tests by [@thejcannon](https://github.com/thejcannon) in [#487](https://github.com/jdx/hk/pull/487)
- Do some test gardening by [@thejcannon](https://github.com/thejcannon) in [#497](https://github.com/jdx/hk/pull/497)
- Clean up `test/pkl_config_errors.bats` by [@thejcannon](https://github.com/thejcannon) in [#500](https://github.com/jdx/hk/pull/500)
- add yamllint tests by [@thejcannon](https://github.com/thejcannon) in [#509](https://github.com/jdx/hk/pull/509)

### 📦️ Dependency Updates

- update swatinem/rust-cache digest to 779680d by [@renovate[bot]](https://github.com/renovate[bot]) in [#495](https://github.com/jdx/hk/pull/495)
- update anthropics/claude-code-action digest to 6337623 by [@renovate[bot]](https://github.com/renovate[bot]) in [#494](https://github.com/jdx/hk/pull/494)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#502](https://github.com/jdx/hk/pull/502)

### New Contributors

- @hituzi-no-sippo made their first contribution in [#511](https://github.com/jdx/hk/pull/511)

## [1.26.0](https://github.com/jdx/hk/compare/v1.25.0..v1.26.0) - 2025-12-04

### 🚀 Features

- Split `taplo` into `taplo` and `taplo_format` by [@thejcannon](https://github.com/thejcannon) in [#466](https://github.com/jdx/hk/pull/466)
- add pkl_format builtin for pkl 0.30 formatter by [@jdx](https://github.com/jdx) in [#475](https://github.com/jdx/hk/pull/475)
- add check-conventional-commit utility and built-in by [@joonas](https://github.com/joonas) in [#477](https://github.com/jdx/hk/pull/477)
- add mise builtin by [@hisaac](https://github.com/hisaac) in [#480](https://github.com/jdx/hk/pull/480)
- forward HTTP proxy env vars to pkl by [@jdx](https://github.com/jdx) in [#486](https://github.com/jdx/hk/pull/486)

### 🐛 Bug Fixes

- Fix docs build GHA by [@thejcannon](https://github.com/thejcannon) in [#471](https://github.com/jdx/hk/pull/471)
- improve progress bar accuracy for skipped steps and OSC alignment by [@jdx](https://github.com/jdx) in [#472](https://github.com/jdx/hk/pull/472)
- cleaner error output for command failures by [@jdx](https://github.com/jdx) in [#474](https://github.com/jdx/hk/pull/474)
- update mise builtin glob by [@hisaac](https://github.com/hisaac) in [#482](https://github.com/jdx/hk/pull/482)

### 🚜 Refactor

- Remove pointless stage test by [@thejcannon](https://github.com/thejcannon) in [#484](https://github.com/jdx/hk/pull/484)
- Move `black` from mise config to tool stub, for testing, and test the builtin by [@thejcannon](https://github.com/thejcannon) in [#483](https://github.com/jdx/hk/pull/483)
- Move category/description to annotation by [@thejcannon](https://github.com/thejcannon) in [#485](https://github.com/jdx/hk/pull/485)

### 📚 Documentation

- Generate `configuration` docs from `settings.toml` in-build by [@thejcannon](https://github.com/thejcannon) in [#461](https://github.com/jdx/hk/pull/461)
- generate builtins docs from Pkl instead of manual sync by [@jdx](https://github.com/jdx) in [#476](https://github.com/jdx/hk/pull/476)

### 🧪 Testing

- Stub ktlint and add tests to builtin by [@thejcannon](https://github.com/thejcannon) in [#488](https://github.com/jdx/hk/pull/488)
- Bump pkl, fix the builtin, and add tests by [@thejcannon](https://github.com/thejcannon) in [#489](https://github.com/jdx/hk/pull/489)

### 🔍 Other Changes

- updated mise lockfile by [@jdx](https://github.com/jdx) in [b10d2e6](https://github.com/jdx/hk/commit/b10d2e6070c373b218379f3b13187e821c698365)

### 📦️ Dependency Updates

- update jdx/mise-action digest to 146a281 by [@renovate[bot]](https://github.com/renovate[bot]) in [#479](https://github.com/jdx/hk/pull/479)
- update anthropics/claude-code-action digest to a7e4c51 by [@renovate[bot]](https://github.com/renovate[bot]) in [#478](https://github.com/jdx/hk/pull/478)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [#481](https://github.com/jdx/hk/pull/481)

### New Contributors

- @hisaac made their first contribution in [#482](https://github.com/jdx/hk/pull/482)

## [1.25.0](https://github.com/jdx/hk/compare/v1.24.1..v1.25.0) - 2025-11-25

### 🚀 Features

- add fix_smart_quotes builtin by [@joonas](https://github.com/joonas) in [#463](https://github.com/jdx/hk/pull/463)

### 🐛 Bug Fixes

- Use `stage = "<JOB_FILES>"` for the builtins by [@thejcannon](https://github.com/thejcannon) in [#465](https://github.com/jdx/hk/pull/465)
- Actually makes `files` for step tests default to write keys by [@thejcannon](https://github.com/thejcannon) in [#464](https://github.com/jdx/hk/pull/464)
- remove test cleanup to prevent race conditions by [@jdx](https://github.com/jdx) in [#468](https://github.com/jdx/hk/pull/468)

## [1.24.1](https://github.com/jdx/hk/compare/v1.24.0..v1.24.1) - 2025-11-22

### ⚡ Performance

- show progress bars before expensive git status call by [@jdx](https://github.com/jdx) in [#459](https://github.com/jdx/hk/pull/459)

## [1.24.0](https://github.com/jdx/hk/compare/v1.23.0..v1.24.0) - 2025-11-21

### 🚀 Features

- hook stage by [@thejcannon](https://github.com/thejcannon) in [#448](https://github.com/jdx/hk/pull/448)

### 🐛 Bug Fixes

- Pass/render `stdin` for `hk test` tests by [@thejcannon](https://github.com/thejcannon) in [#455](https://github.com/jdx/hk/pull/455)

### 📚 Documentation

- Fix `from_ref` docstring by [@thejcannon](https://github.com/thejcannon) in [#454](https://github.com/jdx/hk/pull/454)

### ⚡ Performance

- skip stash operations when no unstaged changes by [@jdx](https://github.com/jdx) in [#457](https://github.com/jdx/hk/pull/457)
- skip staging when jobs are skipped by conditions by [@jdx](https://github.com/jdx) in [#458](https://github.com/jdx/hk/pull/458)

## [1.23.0](https://github.com/jdx/hk/compare/v1.22.0..v1.23.0) - 2025-11-21

### 🚀 Features

- **(vacuum)** new builtin by [@scop](https://github.com/scop) in [#414](https://github.com/jdx/hk/pull/414)
- add --stats flag to show file counts per step by [@jdx](https://github.com/jdx) in [#446](https://github.com/jdx/hk/pull/446)
- Plumb `stage` through CLI and PKL by [@thejcannon](https://github.com/thejcannon) in [#442](https://github.com/jdx/hk/pull/442)

### 🐛 Bug Fixes

- **(cli)** check help description by [@scop](https://github.com/scop) in [#439](https://github.com/jdx/hk/pull/439)

### 📚 Documentation

- **(stash)** rephrase uncommitted -> unstaged by [@scop](https://github.com/scop) in [#451](https://github.com/jdx/hk/pull/451)
- re-Remove "auto" stash value by [@thejcannon](https://github.com/thejcannon) in [#444](https://github.com/jdx/hk/pull/444)
- Delete `schema.md` by [@thejcannon](https://github.com/thejcannon) in [#445](https://github.com/jdx/hk/pull/445)
- fix --fix description by [@scop](https://github.com/scop) in [#450](https://github.com/jdx/hk/pull/450)

### 📦️ Dependency Updates

- update actions/checkout digest to 93cb6ef by [@renovate[bot]](https://github.com/renovate[bot]) in [#452](https://github.com/jdx/hk/pull/452)
- update anthropics/claude-code-action digest to 6902c22 by [@renovate[bot]](https://github.com/renovate[bot]) in [#453](https://github.com/jdx/hk/pull/453)

## [1.22.0](https://github.com/jdx/hk/compare/v1.21.1..v1.22.0) - 2025-11-19

### 🚀 Features

- Add `stdin` to step config by [@thejcannon](https://github.com/thejcannon) in [#435](https://github.com/jdx/hk/pull/435)

### 🐛 Bug Fixes

- save patch backup files when using git as stash method by [@jdx](https://github.com/jdx) in [#434](https://github.com/jdx/hk/pull/434)

### 📚 Documentation

- Clarify `stash` default (behavior) by [@thejcannon](https://github.com/thejcannon) in [#431](https://github.com/jdx/hk/pull/431)
- Clarify hook fix default by [@thejcannon](https://github.com/thejcannon) in [#433](https://github.com/jdx/hk/pull/433)

## [1.21.1](https://github.com/jdx/hk/compare/v1.21.0..v1.21.1) - 2025-11-19

### 🐛 Bug Fixes

- **(ruff)** Make `ruff` respect user config `exclude` by [@thejcannon](https://github.com/thejcannon) in [#421](https://github.com/jdx/hk/pull/421)
- **(ruff_format)** Pass `--force-exclude` to `ruff format` (as well) by [@thejcannon](https://github.com/thejcannon) in [#428](https://github.com/jdx/hk/pull/428)
- Fix --check docstring by [@thejcannon](https://github.com/thejcannon) in [#423](https://github.com/jdx/hk/pull/423)
- Configuration Read Support YML File Extension by [@hcoona](https://github.com/hcoona) in [#427](https://github.com/jdx/hk/pull/427)
- treat check_list_files stderr as informational, not an error by [@jdx](https://github.com/jdx) in [#425](https://github.com/jdx/hk/pull/425)
- remove trailing whitespace in ruff_format.pkl by [@jdx](https://github.com/jdx) in [9f4abdc](https://github.com/jdx/hk/commit/9f4abdc13d91faeacd39771996cbf66fae7ffc2c)

### 🚜 Refactor

- Enable `trailing-whitespace` in this repo by [@thejcannon](https://github.com/thejcannon) in [#429](https://github.com/jdx/hk/pull/429)

### 📚 Documentation

- Don't suggest configuring hk in config env by [@thejcannon](https://github.com/thejcannon) in [#424](https://github.com/jdx/hk/pull/424)

### New Contributors

- @thejcannon made their first contribution in [#428](https://github.com/jdx/hk/pull/428)
- @hcoona made their first contribution in [#427](https://github.com/jdx/hk/pull/427)

## [1.21.0](https://github.com/jdx/hk/compare/v1.20.0..v1.21.0) - 2025-11-15

### 🚀 Features

- **(dprint)** new builtin by [@scop](https://github.com/scop) in [#402](https://github.com/jdx/hk/pull/402)
- **(mypy,ruff,ruff_format)** associate with .pyi by [@scop](https://github.com/scop) in [#404](https://github.com/jdx/hk/pull/404)
- **(prettier)** support Vue files by [@minusfive](https://github.com/minusfive) in [#388](https://github.com/jdx/hk/pull/388)
- **(terraform,tofu)** include .tftest.hcl in glob by [@scop](https://github.com/scop) in [#397](https://github.com/jdx/hk/pull/397)
- **(tflint)** add fix command by [@scop](https://github.com/scop) in [#401](https://github.com/jdx/hk/pull/401)
- **(typos)** new builtin by [@scop](https://github.com/scop) in [#400](https://github.com/jdx/hk/pull/400)
- use recursive glob patterns in all builtins by [@jdx](https://github.com/jdx) in [#383](https://github.com/jdx/hk/pull/383)
- shfmt improvements by [@scop](https://github.com/scop) in [#410](https://github.com/jdx/hk/pull/410)
- add content-based file type matching by [@jdx](https://github.com/jdx) in [#416](https://github.com/jdx/hk/pull/416)
- add clap-sort unit test and sort CLI flags alphabetically by [@jdx](https://github.com/jdx) in [#419](https://github.com/jdx/hk/pull/419)
- Add alternate config directory support with tests by [@jdx](https://github.com/jdx) in [#407](https://github.com/jdx/hk/pull/407)

### 🐛 Bug Fixes

- **(golangci-lint)** check with --fix=false by [@scop](https://github.com/scop) in [#399](https://github.com/jdx/hk/pull/399)
- **(shfmt)** don't pass -s by [@scop](https://github.com/scop) in [#398](https://github.com/jdx/hk/pull/398)
- **(tf_lint)** don't pass filenames by [@scop](https://github.com/scop) in [#396](https://github.com/jdx/hk/pull/396)
- Import elixir builtins by [@arthurcogo](https://github.com/arthurcogo) in [#390](https://github.com/jdx/hk/pull/390)
- Add warning for existing Git hooks path by [@jdx](https://github.com/jdx) in [#409](https://github.com/jdx/hk/pull/409)
- prevent untracked files from being staged with <JOB_FILES> by [@jdx](https://github.com/jdx) in [#408](https://github.com/jdx/hk/pull/408)

### 📚 Documentation

- Add Elixir builtins to docs by [@arthurcogo](https://github.com/arthurcogo) in [#389](https://github.com/jdx/hk/pull/389)
- glossary grammar fix by [@scop](https://github.com/scop) in [#395](https://github.com/jdx/hk/pull/395)
- fix link to Pkl language docs by [@scop](https://github.com/scop) in [#394](https://github.com/jdx/hk/pull/394)

### 📦️ Dependency Updates

- update anthropics/claude-code-action digest to 8a1c437 by [@renovate[bot]](https://github.com/renovate[bot]) in [#391](https://github.com/jdx/hk/pull/391)
- update jdx/mise-action digest to be3be22 by [@renovate[bot]](https://github.com/renovate[bot]) in [#392](https://github.com/jdx/hk/pull/392)
- update github artifact actions (major) by [@renovate[bot]](https://github.com/renovate[bot]) in [#393](https://github.com/jdx/hk/pull/393)
- update rust crate infer to 0.19 by [@renovate[bot]](https://github.com/renovate[bot]) in [#418](https://github.com/jdx/hk/pull/418)
- update jdx/mise-action digest to 9dc7d5d by [@renovate[bot]](https://github.com/renovate[bot]) in [#417](https://github.com/jdx/hk/pull/417)

### New Contributors

- @scop made their first contribution in [#410](https://github.com/jdx/hk/pull/410)
- @arthurcogo made their first contribution in [#390](https://github.com/jdx/hk/pull/390)
- @minusfive made their first contribution in [#388](https://github.com/jdx/hk/pull/388)

## [1.20.0](https://github.com/jdx/hk/compare/v1.19.0..v1.20.0) - 2025-10-29

### 🚀 Features

- add tofu (OpenTofu) builtin for formatting by [@jdx](https://github.com/jdx) in [#380](https://github.com/jdx/hk/pull/380)
- make `hk install` only install if in the tree of a git repo. by [@donalmacc](https://github.com/donalmacc) in [#382](https://github.com/jdx/hk/pull/382)

### 🐛 Bug Fixes

- **(shfmt)** use -s for check and fix by [@bhanuprasad14](https://github.com/bhanuprasad14) in [6b15e0d](https://github.com/jdx/hk/commit/6b15e0dc550d73d32d7c8430a463c99c58c7d07e)
- add symlink filtering for steps to prevent prettier errors by [@jdx](https://github.com/jdx) in [#372](https://github.com/jdx/hk/pull/372)

### 🔍 Other Changes

- update clx submodule to add OSC progress bars by [@jdx](https://github.com/jdx) in [#373](https://github.com/jdx/hk/pull/373)

### 📦️ Dependency Updates

- update actions/download-artifact digest to d3f86a1 by [@renovate[bot]](https://github.com/renovate[bot]) in [#369](https://github.com/jdx/hk/pull/369)
- update actions/upload-artifact digest to ea165f8 by [@renovate[bot]](https://github.com/renovate[bot]) in [#370](https://github.com/jdx/hk/pull/370)
- update anthropics/claude-code-action digest to f30f5ee by [@renovate[bot]](https://github.com/renovate[bot]) in [#374](https://github.com/jdx/hk/pull/374)
- update actions/download-artifact action to v5 by [@renovate[bot]](https://github.com/renovate[bot]) in [#375](https://github.com/jdx/hk/pull/375)
- update amannn/action-semantic-pull-request action to v6 by [@renovate[bot]](https://github.com/renovate[bot]) in [#376](https://github.com/jdx/hk/pull/376)
- update apple-actions/import-codesign-certs action to v5 by [@renovate[bot]](https://github.com/renovate[bot]) in [#377](https://github.com/jdx/hk/pull/377)
- update jdx/mise-action action to v3 by [@renovate[bot]](https://github.com/renovate[bot]) in [#378](https://github.com/jdx/hk/pull/378)

### New Contributors

- @donalmacc made their first contribution in [#382](https://github.com/jdx/hk/pull/382)

## [1.19.0](https://github.com/jdx/hk/compare/v1.18.3..v1.19.0) - 2025-10-15

### 🚀 Features

- add nix flake compatibility by [@chadac](https://github.com/chadac) in [#361](https://github.com/jdx/hk/pull/361)
- update biome pkl builtins to use biome v2 flags by [@ic4l4s9c](https://github.com/ic4l4s9c) in [#366](https://github.com/jdx/hk/pull/366)

### 🐛 Bug Fixes

- add nix version to package metadata by [@chadac](https://github.com/chadac) in [#363](https://github.com/jdx/hk/pull/363)
- suppress stash probe stderr and preserve stash on restoration failure by [@jdx](https://github.com/jdx) in [#367](https://github.com/jdx/hk/pull/367)

### 🔍 Other Changes

- bump xx by [@jdx](https://github.com/jdx) in [#362](https://github.com/jdx/hk/pull/362)

### New Contributors

- @ic4l4s9c made their first contribution in [#366](https://github.com/jdx/hk/pull/366)
- @chadac made their first contribution in [#363](https://github.com/jdx/hk/pull/363)

## [1.18.3](https://github.com/jdx/hk/compare/v1.18.2..v1.18.3) - 2025-10-07

### 🚀 Features

- add {{job_files}} template for dynamic staging by [@jdx](https://github.com/jdx) in [#358](https://github.com/jdx/hk/pull/358)

### 🐛 Bug Fixes

- stash untracked files during partial stashes when HK_STASH_UNTRACKED=true by [@jdx](https://github.com/jdx) in [#357](https://github.com/jdx/hk/pull/357)

## [1.18.2](https://github.com/jdx/hk/compare/v1.18.1..v1.18.2) - 2025-10-06

### 🐛 Bug Fixes

- stage directive to include untracked files matching globs by [@jdx](https://github.com/jdx) in [#355](https://github.com/jdx/hk/pull/355)

## [1.18.1](https://github.com/jdx/hk/compare/v1.18.0..v1.18.1) - 2025-10-05

### 🐛 Bug Fixes

- prevent race condition when files are deleted between collection and execution by [@jdx](https://github.com/jdx) in [#353](https://github.com/jdx/hk/pull/353)

## [1.18.0](https://github.com/jdx/hk/compare/v1.17.0..v1.18.0) - 2025-10-05

### 🚀 Features

- add fix-smart-quotes util by [@joonas](https://github.com/joonas) in [#348](https://github.com/jdx/hk/pull/348)

### 🐛 Bug Fixes

- add Windows support by guarding Unix-specific file permission APIs by [@jdx](https://github.com/jdx) in [#349](https://github.com/jdx/hk/pull/349)
- handle missing files in update-version script by [@jdx](https://github.com/jdx) in [#350](https://github.com/jdx/hk/pull/350)
- rewrite update-version script to avoid pipefail issues by [@jdx](https://github.com/jdx) in [211b1ac](https://github.com/jdx/hk/commit/211b1ac4850a5634e5bc6f11fb70cf7ad8f6d7cb)
- run render before update-version in release script by [@jdx](https://github.com/jdx) in [35d2df3](https://github.com/jdx/hk/commit/35d2df37c2e453fe4587a56452da6906ebeb2c66)
- use [0-9] instead of \d in ripgrep pattern for better compatibility by [@jdx](https://github.com/jdx) in [cf8ebb0](https://github.com/jdx/hk/commit/cf8ebb08036f105fed6eb787254ebd1c468208cc)
- explicitly specify search path for ripgrep in update-version script by [@jdx](https://github.com/jdx) in [5666f96](https://github.com/jdx/hk/commit/5666f96d1fdbecd507f24034e5ec7d98c793f342)

### 🔍 Other Changes

- add diagnostic output to update-version script by [@jdx](https://github.com/jdx) in [aaeea63](https://github.com/jdx/hk/commit/aaeea63c071d4709dcab69a5bae4a56a6752da18)
- add more file existence checks by [@jdx](https://github.com/jdx) in [cbace40](https://github.com/jdx/hk/commit/cbace4055e2aaafadb53ae0db81275da7bbe7333)
- test rg pattern matching in CI environment by [@jdx](https://github.com/jdx) in [a52ea46](https://github.com/jdx/hk/commit/a52ea4663655a41afb6abf9c8e112308f5314af4)

### New Contributors

- @joonas made their first contribution in [#348](https://github.com/jdx/hk/pull/348)

## [1.17.0](https://github.com/jdx/hk/compare/v1.16.0..v1.17.0) - 2025-10-05

### 🚀 Features

- Add hk util trailing-whitespace command by [@jdx](https://github.com/jdx) in [#319](https://github.com/jdx/hk/pull/319)
- add mixed_line_ending builtin by [@jdx](https://github.com/jdx) in [#324](https://github.com/jdx/hk/pull/324)
- add check_symlinks builtin by [@jdx](https://github.com/jdx) in [#326](https://github.com/jdx/hk/pull/326)
- add check_executables_have_shebangs builtin by [@jdx](https://github.com/jdx) in [#325](https://github.com/jdx/hk/pull/325)
- Add check-merge-conflict util command and builtin by [@jdx](https://github.com/jdx) in [#322](https://github.com/jdx/hk/pull/322)
- add check_case_conflict builtin by [@jdx](https://github.com/jdx) in [#323](https://github.com/jdx/hk/pull/323)
- add detect_private_key builtin by [@jdx](https://github.com/jdx) in [#332](https://github.com/jdx/hk/pull/332)
- add check_added_large_files builtin by [@jdx](https://github.com/jdx) in [#329](https://github.com/jdx/hk/pull/329)
- add python_debug_statements builtin by [@jdx](https://github.com/jdx) in [#331](https://github.com/jdx/hk/pull/331)
- add python_check_ast builtin by [@jdx](https://github.com/jdx) in [#330](https://github.com/jdx/hk/pull/330)
- add no_commit_to_branch builtin by [@jdx](https://github.com/jdx) in [#333](https://github.com/jdx/hk/pull/333)
- add check_byte_order_marker and fix_byte_order_marker builtins by [@jdx](https://github.com/jdx) in [#328](https://github.com/jdx/hk/pull/328)
- add regex pattern support for glob and exclude by [@jdx](https://github.com/jdx) in [#336](https://github.com/jdx/hk/pull/336)
- automatically batch large file lists to prevent ARG_MAX errors by [@jdx](https://github.com/jdx) in [#338](https://github.com/jdx/hk/pull/338)

### 🐛 Bug Fixes

- Add validation for stage attribute requiring fix command by [@jdx](https://github.com/jdx) in [#327](https://github.com/jdx/hk/pull/327)
- display stderr when check_list_files returns empty list by [@jdx](https://github.com/jdx) in [#334](https://github.com/jdx/hk/pull/334)
- added new builtins to Builtins.pkl by [@jdx](https://github.com/jdx) in [b8a2b17](https://github.com/jdx/hk/commit/b8a2b17fcaff6f2bbc792d7e236a6c033d924bba)
- enable experimental settings in mise.toml for swift support by [@jdx](https://github.com/jdx) in [#342](https://github.com/jdx/hk/pull/342)
- correct airflow migration test to expect local imports by [@jdx](https://github.com/jdx) in [#343](https://github.com/jdx/hk/pull/343)
- make final CI check always run and fail if dependencies fail by [@jdx](https://github.com/jdx) in [#344](https://github.com/jdx/hk/pull/344)
- add ruff format to ruff builtin by [@jdx](https://github.com/jdx) in [#340](https://github.com/jdx/hk/pull/340)
- update release-plz to automatically update version refs in docs by [@jdx](https://github.com/jdx) in [#339](https://github.com/jdx/hk/pull/339)
- enable rename detection in git status by [@jdx](https://github.com/jdx) in [#347](https://github.com/jdx/hk/pull/347)

### 🚜 Refactor

- Split util module into separate files by [@jdx](https://github.com/jdx) in [#321](https://github.com/jdx/hk/pull/321)

### 🧪 Testing

- remove flaky ruby vendoring test by [@jdx](https://github.com/jdx) in [#345](https://github.com/jdx/hk/pull/345)

### 🛡️ Security

- migrate pre-commit by [@jdx](https://github.com/jdx) in [#318](https://github.com/jdx/hk/pull/318)

### 🔍 Other Changes

- split CI runs into parallel jobs and add docs-sync mise task by [@jdx](https://github.com/jdx) in [#337](https://github.com/jdx/hk/pull/337)
- remove v0 pkl files from docs/public by [@jdx](https://github.com/jdx) in [#341](https://github.com/jdx/hk/pull/341)
- remove swift from mise tools and skip swift tests when unavailable by [@jdx](https://github.com/jdx) in [#346](https://github.com/jdx/hk/pull/346)

## [1.16.0](https://github.com/jdx/hk/compare/v1.15.7..v1.16.0) - 2025-10-02

### 🚀 Features

- add HK_STAGE setting to control automatic staging of fixed files by [@jdx](https://github.com/jdx) in [#313](https://github.com/jdx/hk/pull/313)
- suppress check output_summary when fixer runs with check_first by [@jdx](https://github.com/jdx) in [#315](https://github.com/jdx/hk/pull/315)

### 🐛 Bug Fixes

- --slow flag now properly enables slow profile by [@jdx](https://github.com/jdx) in [#317](https://github.com/jdx/hk/pull/317)

### 📚 Documentation

- Update getting_started.md by [@jdx](https://github.com/jdx) in [a8c1a35](https://github.com/jdx/hk/commit/a8c1a355e7770dbbf8a98b16678bef82e7490817)

### 🔍 Other Changes

- Update getting_started.md by [@jdx](https://github.com/jdx) in [58c0564](https://github.com/jdx/hk/commit/58c0564e0197e7cd655a385ff4563e2ccaef6188)

## [1.15.7](https://github.com/jdx/hk/compare/v1.15.6..v1.15.7) - 2025-09-29

### 🐛 Bug Fixes

- preserve unstaged content and trailing newlines in git stash operations by [@jdx](https://github.com/jdx) in [#310](https://github.com/jdx/hk/pull/310)
- issue with files being staged that were fixer did not modify by [@jdx](https://github.com/jdx) in [#312](https://github.com/jdx/hk/pull/312)

## [1.15.6](https://github.com/jdx/hk/compare/v1.15.5..v1.15.6) - 2025-09-25

### 🐛 Bug Fixes

- issue with generated file staging by [@jdx](https://github.com/jdx) in [#307](https://github.com/jdx/hk/pull/307)

## [1.15.5](https://github.com/jdx/hk/compare/v1.15.4..v1.15.5) - 2025-09-22

### 🐛 Bug Fixes

- ensure stash cleanup by [@jdx](https://github.com/jdx) in [#302](https://github.com/jdx/hk/pull/302)
- restore unstaged over fixer regression by [@jdx](https://github.com/jdx) in [#304](https://github.com/jdx/hk/pull/304)

## [1.15.4](https://github.com/jdx/hk/compare/v1.15.3..v1.15.4) - 2025-09-22

### 🐛 Bug Fixes

- scope staging to step job files to avoid unrelated file commits; add lockfile regression test by [@jdx](https://github.com/jdx) in [#300](https://github.com/jdx/hk/pull/300)

## [1.15.3](https://github.com/jdx/hk/compare/v1.15.2..v1.15.3) - 2025-09-21

### 🐛 Bug Fixes

- prevent duplicate _type fields in JSON cache for groups by [@jdx](https://github.com/jdx) in [#297](https://github.com/jdx/hk/pull/297)
- add top-level exclude property to hk.pkl by [@jdx](https://github.com/jdx) in [#299](https://github.com/jdx/hk/pull/299)

## [1.15.2](https://github.com/jdx/hk/compare/v1.15.1..v1.15.2) - 2025-09-20

### 🐛 Bug Fixes

- prettier bugs; stash/unstash robustness; preserve EOF newline by [@jdx](https://github.com/jdx) in [#293](https://github.com/jdx/hk/pull/293)

### 📚 Documentation

- remove references to alternative config formats by [@jdx](https://github.com/jdx) in [5e497b6](https://github.com/jdx/hk/commit/5e497b6a9babdddeb78ed0de58a5167c541b6128)

## [1.15.1](https://github.com/jdx/hk/compare/v1.15.0..v1.15.1) - 2025-09-19

### 🐛 Bug Fixes

- Skip any hunks that begin before the current position to avoid partial re-application by [@jdx](https://github.com/jdx) in [8325a66](https://github.com/jdx/hk/commit/8325a66d7b6b85b672c8780b6f5a0e10af5dc0ce)

## [1.15.0](https://github.com/jdx/hk/compare/v1.14.0..v1.15.0) - 2025-09-19

### 🚀 Features

- **(docs)** add custom VitePress theme with unique branding by [@jdx](https://github.com/jdx) in [#287](https://github.com/jdx/hk/pull/287)

### 🐛 Bug Fixes

- handle fixes and unstaged hunks in the same file by [@jdx](https://github.com/jdx) in [#283](https://github.com/jdx/hk/pull/283)

### 📦️ Dependency Updates

- pin dependencies by [@renovate[bot]](https://github.com/renovate[bot]) in [#288](https://github.com/jdx/hk/pull/288)
- update actions/checkout action to v5 by [@renovate[bot]](https://github.com/renovate[bot]) in [#289](https://github.com/jdx/hk/pull/289)
- update actions/download-artifact action to v5 by [@renovate[bot]](https://github.com/renovate[bot]) in [#290](https://github.com/jdx/hk/pull/290)
- update actions/upload-pages-artifact action to v4 by [@renovate[bot]](https://github.com/renovate[bot]) in [#291](https://github.com/jdx/hk/pull/291)

## [1.14.0](https://github.com/jdx/hk/compare/v1.13.7..v1.14.0) - 2025-09-18

### 🚀 Features

- centralized settings registry with codegen by [@jdx](https://github.com/jdx) in [#284](https://github.com/jdx/hk/pull/284)

### 🔍 Other Changes

- removed snapshot file by [@bhanuprasad14](https://github.com/bhanuprasad14) in [0952af5](https://github.com/jdx/hk/commit/0952af5dc4516a309d93da74155935c48eed81d1)
- Extract Pkl error handling into separate method by [@jdx](https://github.com/jdx) in [e62cb24](https://github.com/jdx/hk/commit/e62cb2490c6917fe70836b543e532348cd3722f4)

## [1.13.7](https://github.com/jdx/hk/compare/v1.13.6..v1.13.7) - 2025-09-17

### 🔍 Other Changes

- include all Pkl package files (zip, sha256, and raw) in artifact and release by [@jdx](https://github.com/jdx) in [fbea8ff](https://github.com/jdx/hk/commit/fbea8ff4591e9ed6f63abd0cff3fd640f9e860d3)

## [1.13.6](https://github.com/jdx/hk/compare/v1.13.5..v1.13.6) - 2025-09-17

### 🔍 Other Changes

- fix build-pkl upload path to use mise dist (docs/public/pkl) by [@jdx](https://github.com/jdx) in [6745830](https://github.com/jdx/hk/commit/6745830a9f5f4bb949216b682ba501119aa4262f)

## [1.13.5](https://github.com/jdx/hk/compare/v1.13.4..v1.13.5) - 2025-09-17

### 🔍 Other Changes

- fix pkl release building by [@jdx](https://github.com/jdx) in [#278](https://github.com/jdx/hk/pull/278)
- enable cache for release-plz by [@jdx](https://github.com/jdx) in [85195fa](https://github.com/jdx/hk/commit/85195fadfcaa50137d3807b165d924bcabbc6d0a)

## [1.13.4](https://github.com/jdx/hk/compare/v1.13.3..v1.13.4) - 2025-09-17

### 🐛 Bug Fixes

- explicitly install pkl and run package command directly by [@jdx](https://github.com/jdx) in [#276](https://github.com/jdx/hk/pull/276)

## [1.13.3](https://github.com/jdx/hk/compare/v1.13.2..v1.13.3) - 2025-09-17

### 🔍 Other Changes

- diagnose pkl package failure in release workflow by [@jdx](https://github.com/jdx) in [#274](https://github.com/jdx/hk/pull/274)

## [1.13.2](https://github.com/jdx/hk/compare/v1.13.1..v1.13.2) - 2025-09-17

### 🐛 Bug Fixes

- use simple directory path for pkl artifact upload by [@jdx](https://github.com/jdx) in [#272](https://github.com/jdx/hk/pull/272)

## [1.13.1](https://github.com/jdx/hk/compare/v1.13.0..v1.13.1) - 2025-09-17

### 🐛 Bug Fixes

- correct pkl package artifact path in release workflow by [@jdx](https://github.com/jdx) in [#271](https://github.com/jdx/hk/pull/271)

## [1.13.0](https://github.com/jdx/hk/compare/v1.12.1..v1.13.0) - 2025-09-17

### 🚀 Features

- add tracing and performance diagnostics support by [@jdx](https://github.com/jdx) in [3045a38](https://github.com/jdx/hk/commit/3045a3826e4b1c4213dbccadb7dc1ce442a814fa)
- add tracing and performance diagnostics support by [@jdx](https://github.com/jdx) in [#259](https://github.com/jdx/hk/pull/259)
- comprehensive configuration unification with proper precedence and union semantics by [@jdx](https://github.com/jdx) in [#266](https://github.com/jdx/hk/pull/266)
- centralized skip configuration for steps and hooks by [@jdx](https://github.com/jdx) in [#268](https://github.com/jdx/hk/pull/268)

### 🐛 Bug Fixes

- pre-commit partial staging: honor env stash, alias patch-file, robust partial stash by [@jdx](https://github.com/jdx) in [#267](https://github.com/jdx/hk/pull/267)

### 📚 Documentation

- add comprehensive schema reference and built-in linters documentation by [@jdx](https://github.com/jdx) in [#261](https://github.com/jdx/hk/pull/261)
- add comprehensive logging and debugging guide by [@jdx](https://github.com/jdx) in [#263](https://github.com/jdx/hk/pull/263)
- add glossary and update sidebar navigation by [@jdx](https://github.com/jdx) in [#264](https://github.com/jdx/hk/pull/264)
- document configuration unification and skip configuration features by [@jdx](https://github.com/jdx) in [#269](https://github.com/jdx/hk/pull/269)

### 🔍 Other Changes

- **(ci)** include Pkl artifacts in releases; support manual version input by [@jdx](https://github.com/jdx) in [#265](https://github.com/jdx/hk/pull/265)
- mise.lock by [@bhanuprasad14](https://github.com/bhanuprasad14) in [5a5a5d0](https://github.com/jdx/hk/commit/5a5a5d03727a72a260383f67eb7696857894d664)

### New Contributors

- @bhanuprasad14 made their first contribution

## [1.12.1](https://github.com/jdx/hk/compare/v1.12.0..v1.12.1) - 2025-09-13

### 🐛 Bug Fixes

- include pkl packages in releases by [@jdx](https://github.com/jdx) in [#227](https://github.com/jdx/hk/pull/227)
- improve stashing error handling and robustness by [@jdx](https://github.com/jdx) in [#229](https://github.com/jdx/hk/pull/229)
- only show fix help message when running in check mode by [@jdx](https://github.com/jdx) in [#230](https://github.com/jdx/hk/pull/230)

## [1.12.0](https://github.com/jdx/hk/compare/v1.11.2..v1.12.0) - 2025-09-07

### 🚀 Features

- display fix instructions when running under check by [@jdx](https://github.com/jdx) in [#223](https://github.com/jdx/hk/pull/223)

## [1.11.2](https://github.com/jdx/hk/compare/v1.11.1..v1.11.2) - 2025-09-07

### 🔍 Other Changes

- remove gh release create from release-plz by [@jdx](https://github.com/jdx) in [ae69d4a](https://github.com/jdx/hk/commit/ae69d4acc39f95752a32907c53e89476da5366bc)

## [1.11.1](https://github.com/jdx/hk/compare/v1.11.0..v1.11.1) - 2025-09-07

### 🐛 Bug Fixes

- release with gh by [@jdx](https://github.com/jdx) in [7d10b8d](https://github.com/jdx/hk/commit/7d10b8d8c356b5207bbadd57ebeccdfaeca55d71)

## [1.11.0](https://github.com/jdx/hk/compare/v1.10.7..v1.11.0) - 2025-09-06

### 🚀 Features

- **(test)** support before/after commands in hk test by [@jdx](https://github.com/jdx) in [#214](https://github.com/jdx/hk/pull/214)
- support fail_fast in hk.pkl (env > config) by [@jdx](https://github.com/jdx) in [#212](https://github.com/jdx/hk/pull/212)

### 🐛 Bug Fixes

- remove period from missin-profile message by [@jdx](https://github.com/jdx) in [5f525a4](https://github.com/jdx/hk/commit/5f525a46e0815c0179f0a49d5bd25656a1e7f0f3)
- add pre-commit task to mise.toml generation by [@jdx](https://github.com/jdx) in [#217](https://github.com/jdx/hk/pull/217)
- prefer unstaged over fixer changes; keep untracked in patch-file by [@jdx](https://github.com/jdx) in [#219](https://github.com/jdx/hk/pull/219)

### 📚 Documentation

- Add missing code block end marker by [@karouf](https://github.com/karouf) in [#213](https://github.com/jdx/hk/pull/213)

### 🔍 Other Changes

- add pkl linter in Builtins by [@aheritier](https://github.com/aheritier) in [#210](https://github.com/jdx/hk/pull/210)
- set gh token by [@jdx](https://github.com/jdx) in [#215](https://github.com/jdx/hk/pull/215)
- support immutable releases by [@jdx](https://github.com/jdx) in [#216](https://github.com/jdx/hk/pull/216)
- Add Claude Code GitHub Workflow by [@jdx](https://github.com/jdx) in [#218](https://github.com/jdx/hk/pull/218)
- bump xx by [@jdx](https://github.com/jdx) in [82dba87](https://github.com/jdx/hk/commit/82dba87d3fc3fcbe25b290570529ea72c7acb31e)
- lint by [@jdx](https://github.com/jdx) in [912e9c8](https://github.com/jdx/hk/commit/912e9c8c028caf966c949d81064a22616b33325c)

### New Contributors

- @karouf made their first contribution in [#213](https://github.com/jdx/hk/pull/213)
- @aheritier made their first contribution in [#210](https://github.com/jdx/hk/pull/210)

## [1.10.7](https://github.com/jdx/hk/compare/v1.10.6..v1.10.7) - 2025-08-27

### 🐛 Bug Fixes

- show `--from-ref` instructions for missing profile warning by [@jdx](https://github.com/jdx) in [#204](https://github.com/jdx/hk/pull/204)

### 📚 Documentation

- document default_branch by [@jdx](https://github.com/jdx) in [#206](https://github.com/jdx/hk/pull/206)

## [1.10.6](https://github.com/jdx/hk/compare/v1.10.5..v1.10.6) - 2025-08-26

### 🔍 Other Changes

- **(cache)** run init after loading cached config to apply warnings/settings\n\nFixes missing profile summary not showing on cached runs. Also ensures env/settings side-effects from config are applied consistently whether read fresh or from cache. by [@jdx](https://github.com/jdx) in [3b08788](https://github.com/jdx/hk/commit/3b08788956718d82e1f612e83cf36b6059e03365)

## [1.10.5](https://github.com/jdx/hk/compare/v1.10.4..v1.10.5) - 2025-08-26

### 🔍 Other Changes

- bump clx by [@jdx](https://github.com/jdx) in [a4e4f5c](https://github.com/jdx/hk/commit/a4e4f5c166d5c9c24d2c158cd7822be8cc4bc7f1)

## [1.10.4](https://github.com/jdx/hk/compare/v1.10.3..v1.10.4) - 2025-08-24

### 🔍 Other Changes

- bump clx by [@jdx](https://github.com/jdx) in [3dccbc4](https://github.com/jdx/hk/commit/3dccbc4484c46c9eb6feff20d4365297b642a832)

## [1.10.3](https://github.com/jdx/hk/compare/v1.10.2..v1.10.3) - 2025-08-24

### 🐛 Bug Fixes

- **(docs)** add v-pre directive to inline code for proper rendering by [@smasato](https://github.com/smasato) in [#200](https://github.com/jdx/hk/pull/200)
- **(step)** include root variant for '**/' stage globs (stage maintainers.yml at repo root) by [@jdx](https://github.com/jdx) in [#198](https://github.com/jdx/hk/pull/198)

### 🔍 Other Changes

- fix msrv job by [@jdx](https://github.com/jdx) in [5590e22](https://github.com/jdx/hk/commit/5590e2293f84907a142bd34334dbd0164bb050b6)

## [1.10.2](https://github.com/jdx/hk/compare/v1.10.1..v1.10.2) - 2025-08-22

### 🐛 Bug Fixes

- use correct expr environment with builtins by [@jdx](https://github.com/jdx) in [2284b33](https://github.com/jdx/hk/commit/2284b334200b5cb17dd06536b84755bf85778021)

### 📚 Documentation

- correct expr examples for git staged file syntax by [@jdx](https://github.com/jdx) in [f1fa1cf](https://github.com/jdx/hk/commit/f1fa1cfebec13cd03b1fb867777af477d433a3fe)

### 🔍 Other Changes

- remove embedded subtrees in favor of submodules by [@jdx](https://github.com/jdx) in [186480d](https://github.com/jdx/hk/commit/186480d317441cce2294a9960932939112dc11d6)
- fetch submodules by [@jdx](https://github.com/jdx) in [397e0d3](https://github.com/jdx/hk/commit/397e0d3ae78375be506963e6fe60900af4c23374)
- fixing release-plz by [@jdx](https://github.com/jdx) in [86a2d79](https://github.com/jdx/hk/commit/86a2d7942f6fa19222e2f6b8311adb8cfab74f20)

## [1.10.1](https://github.com/jdx/hk/compare/v1.10.0..v1.10.1) - 2025-08-22

### 🐛 Bug Fixes

- **(clx)** avoid Unicode slicing panic in truncate_text and previews by using char-safe prefix by [@jdx](https://github.com/jdx) in [3369b59](https://github.com/jdx/hk/commit/3369b591910d2bbdc36f8055021f469c307563ca)

## [1.10.0](https://github.com/jdx/hk/compare/v1.9.2..v1.10.0) - 2025-08-22

### 🚀 Features

- **(progress)** flex-width progress bar by [@jdx](https://github.com/jdx) in [#187](https://github.com/jdx/hk/pull/187)
- expose git status to expr conditions and Tera templates by [@jdx](https://github.com/jdx) in [#191](https://github.com/jdx/hk/pull/191)

### 🐛 Bug Fixes

- handle tera render errors without panic; improve progress UI stability by [@jdx](https://github.com/jdx) in [#190](https://github.com/jdx/hk/pull/190)

### 🔍 Other Changes

- ignore staged entries when worktree deleted (AD); add Bats repro by [@jdx](https://github.com/jdx) in [#188](https://github.com/jdx/hk/pull/188)

## [1.9.2](https://github.com/jdx/hk/compare/v1.9.1..v1.9.2) - 2025-08-19

### 🐛 Bug Fixes

- progress bar with children jobs by [@jdx](https://github.com/jdx) in [#185](https://github.com/jdx/hk/pull/185)
- bug with <clx:flex> tags appearing when they should not by [@jdx](https://github.com/jdx) in [a149229](https://github.com/jdx/hk/commit/a14922982add3abdcfcaee3d47ed2bac6c059bd0)

### 📚 Documentation

- add demo by [@jdx](https://github.com/jdx) in [282a62e](https://github.com/jdx/hk/commit/282a62ead207b294ed13e8b4dbe753f6b69b80f7)

### 🔍 Other Changes

- subtree-sync by [@jdx](https://github.com/jdx) in [b37605f](https://github.com/jdx/hk/commit/b37605fc0239fd9dbc8537fe5db55f7a7ba719ab)
- subtree-sync by [@jdx](https://github.com/jdx) in [d0fc8d3](https://github.com/jdx/hk/commit/d0fc8d34626672952b4162c2ab5186e0a94076bd)
- subtree by [@jdx](https://github.com/jdx) in [be0df56](https://github.com/jdx/hk/commit/be0df564a5147f4e26f2f06dff88579386b13708)

### New Contributors

- @mise-en-dev made their first contribution

## [1.9.1](https://github.com/jdx/hk/compare/v1.9.0..v1.9.1) - 2025-08-19

### 🐛 Bug Fixes

- **(test)** make sandbox opt-in via {{tmp}}; clean fixtures on success; fix builtins to use {{tmp}}; docs: update examples by [@jdx](https://github.com/jdx) in [#182](https://github.com/jdx/hk/pull/182)

### 🔍 Other Changes

- subtree-sync by [@jdx](https://github.com/jdx) in [#184](https://github.com/jdx/hk/pull/184)

## [1.9.0](https://github.com/jdx/hk/compare/v1.8.0..v1.9.0) - 2025-08-19

### 🚀 Features

- **(step)** per-step output summaries (stderr|stdout|combined|hide) by [@jdx](https://github.com/jdx) in [#180](https://github.com/jdx/hk/pull/180)
- add `warning` config to hk.pkl by [@jdx](https://github.com/jdx) in [#162](https://github.com/jdx/hk/pull/162)
- add `{{workspace_files}}` by [@jdx](https://github.com/jdx) in [#177](https://github.com/jdx/hk/pull/177)
- added `hk test` by [@jdx](https://github.com/jdx) in [#178](https://github.com/jdx/hk/pull/178)

### 🐛 Bug Fixes

- make NoFilesToProcess/ConditionFalse take precedence over ProfileNotEnabled by [@jdx](https://github.com/jdx) in [#179](https://github.com/jdx/hk/pull/179)

### 📚 Documentation

- add demo by [@jdx](https://github.com/jdx) in [#181](https://github.com/jdx/hk/pull/181)

## [1.8.0](https://github.com/jdx/hk/compare/v1.7.1..v1.8.0) - 2025-08-18

### 🚀 Features

- **(file)** added mv by [@jdx](https://github.com/jdx) in [794f384](https://github.com/jdx/hk/commit/794f3840e24aa275e7255714bf99125d8bcd91e0)
- **(hash)** added ensure_checksum_sha512 by [@jdx](https://github.com/jdx) in [951573c](https://github.com/jdx/hk/commit/951573ccdfe0c233bc6d6f6b1bb8b17f9f7f2613)
- **(process)** added arg/args by [@jdx](https://github.com/jdx) in [95888e4](https://github.com/jdx/hk/commit/95888e47ef4057c01b0bcdf91d7f712df476db58)
- added support for process::cmd to read stdout/stderr by line by [@jdx](https://github.com/jdx) in [2a39337](https://github.com/jdx/hk/commit/2a3933705a7d99b83004c82b95b14fd4b1daddb5)
- added git module by [@jdx](https://github.com/jdx) in [573040d](https://github.com/jdx/hk/commit/573040d313508959fecef1bdfbf6f2d23651ca2d)
- archive functions by [@jdx](https://github.com/jdx) in [24a95ff](https://github.com/jdx/hk/commit/24a95ff3c00a58d7c5f22356758c40c503080ccf)
- glob function by [@jdx](https://github.com/jdx) in [0a9af8e](https://github.com/jdx/hk/commit/0a9af8eff1e92316a4aea0d73a583cf712427024)
- added file::remove_dir_all by [@jdx](https://github.com/jdx) in [61cad67](https://github.com/jdx/hk/commit/61cad67a06b7fe944acab95abcd786239b9c4b3b)
- http by [@jdx](https://github.com/jdx) in [6065472](https://github.com/jdx/hk/commit/6065472a87d396753a31368f682bbae179cbff44)
- added rustls feature by [@jdx](https://github.com/jdx) in [d611055](https://github.com/jdx/hk/commit/d611055a9bd3297b49cb6b74f1304db1ac1df8d3)
- added hash functions by [@jdx](https://github.com/jdx) in [1c272c4](https://github.com/jdx/hk/commit/1c272c40e19f1e655b5ae83063ce062e28bead98)
- fslock by [@jdx](https://github.com/jdx) in [f4d012a](https://github.com/jdx/hk/commit/f4d012abcd2940ed05726b1f74254da2671c535b)
- reexport fs::file by [@jdx](https://github.com/jdx) in [e694919](https://github.com/jdx/hk/commit/e6949197abf8862efc574dcdee37ea594b929212)
- find_up by [@jdx](https://github.com/jdx) in [c096b24](https://github.com/jdx/hk/commit/c096b24ed5e6adb981a42d910d5392df3b3af295)
- add branch support on clone by [@acesyde](https://github.com/acesyde) in [1e7feb1](https://github.com/jdx/hk/commit/1e7feb1051608b013f1e417399bb49934212b40e)
- added duct cmd expression by [@jdx](https://github.com/jdx) in [d9bbf36](https://github.com/jdx/hk/commit/d9bbf3695144b368be8a23df89622f706b81a34d)
- add ungz method for gzip decompression by [@aniaan](https://github.com/aniaan) in [1e0f797](https://github.com/jdx/hk/commit/1e0f7976d7790f59c22f80714c3a44fee8eeb88c)
- add file and environment utilities from mise by [@jdx](https://github.com/jdx) in [afb8132](https://github.com/jdx/hk/commit/afb8132067c4a748dc74c7f832b95b223e53e125)
- convert xx, clx, and ensembler to git subtrees by [@jdx](https://github.com/jdx) in [8bb6d0b](https://github.com/jdx/hk/commit/8bb6d0be2e676bcd888d19630bbceb9abe3b4ca6)
- added support for process::cmd to read stdout/stderr by line by [@jdx](https://github.com/jdx) in [138e27d](https://github.com/jdx/hk/commit/138e27d7535c672310d154481a727186a08a55ec)
- always show elapsed time by [@jdx](https://github.com/jdx) in [dda0cff](https://github.com/jdx/hk/commit/dda0cffe738a8fc1d3f7fa1fc7b2b140d7af350b)
- added new progress job struct by [@jdx](https://github.com/jdx) in [3f3acdd](https://github.com/jdx/hk/commit/3f3acddbc06752c2046db223b6110dabd2d4b172)
- added body prop by [@jdx](https://github.com/jdx) in [6b1c164](https://github.com/jdx/hk/commit/6b1c1645cfda9f9708c95b7e6f7b9c2d6a4614ff)
- progress bar by [@jdx](https://github.com/jdx) in [5648144](https://github.com/jdx/hk/commit/5648144a41baa050d30bfd6458b00e078a676fc7)
- warn status by [@jdx](https://github.com/jdx) in [0236f0d](https://github.com/jdx/hk/commit/0236f0da975eb8f2196a0d764eff29ee5f9d01dc)
- show arrow on progress bar by [@jdx](https://github.com/jdx) in [b650cb8](https://github.com/jdx/hk/commit/b650cb8eaf815f19a7e6957e0b14be01b2bca541)
- add configurable skip message visibility by [@jdx](https://github.com/jdx) in [c934cbb](https://github.com/jdx/hk/commit/c934cbbc6c475c154f659f0c33fcdd052ba71b08)

### 🐛 Bug Fixes

- **(file)** accept generic content for write() by [@jdx](https://github.com/jdx) in [fa392c7](https://github.com/jdx/hk/commit/fa392c75e70cddc45efa124ba00f0dcac90b3d5f)
- **(file)** create dir before moving by [@jdx](https://github.com/jdx) in [3af89a7](https://github.com/jdx/hk/commit/3af89a7631c09a1355a915df63e388dccb376e0a)
- **(git)** make clone static by [@jdx](https://github.com/jdx) in [c86e7ef](https://github.com/jdx/hk/commit/c86e7ef0f537000a892bbb7f253008ce816e4a8f)
- **(git)** make clone static by [@jdx](https://github.com/jdx) in [db92996](https://github.com/jdx/hk/commit/db92996a4a1de1d530d953a18bb3eec8f2845c7e)
- **(http)** create dir for download by [@jdx](https://github.com/jdx) in [a01a89b](https://github.com/jdx/hk/commit/a01a89b86fa88b586b38ee35e41278fba0d78260)
- bug with stashing unstaged files by [@jdx](https://github.com/jdx) in [#160](https://github.com/jdx/hk/pull/160)
- bug with <clx:flex> tags appearing when they should not by [@jdx](https://github.com/jdx) in [#161](https://github.com/jdx/hk/pull/161)
- lib.rs by [@jdx](https://github.com/jdx) in [3989dbc](https://github.com/jdx/hk/commit/3989dbcee21a08969199a2ebdceae9607366f291)
- use async reqwest by [@jdx](https://github.com/jdx) in [fd1487a](https://github.com/jdx/hk/commit/fd1487aba47d8c6821b87f70d2297475641c57eb)
- hash generics by [@jdx](https://github.com/jdx) in [e1130b1](https://github.com/jdx/hk/commit/e1130b10e7fff7c49740ed35af1d0355e05f91ec)
- chmod zip unarchiving by [@jdx](https://github.com/jdx) in [6001ae2](https://github.com/jdx/hk/commit/6001ae2774570a5c2699a86a4eb7abccdcae0465)
- windows compat by [@jdx](https://github.com/jdx) in [92e1771](https://github.com/jdx/hk/commit/92e1771b8806983e7ef6f2e5afd8be8904380ca1)
- statically link xz by [@jdx](https://github.com/jdx) in [36aa947](https://github.com/jdx/hk/commit/36aa9479a6a4081db475a4ca364b3dbe96f5e128)
- clone options by [@acesyde](https://github.com/acesyde) in [462e4c7](https://github.com/jdx/hk/commit/462e4c766da63af5c398749df665dbd06450e39d)
- add stub make_executable for windows by [@jdx](https://github.com/jdx) in [5bbf842](https://github.com/jdx/hk/commit/5bbf84266030f81060cde35a39095fb7e2c0d5c6)
- make cli name customizable by [@jdx](https://github.com/jdx) in [80e57fa](https://github.com/jdx/hk/commit/80e57fa213622a4f53249c3036b0cc4c26f25830)
- indent with newlines by [@jdx](https://github.com/jdx) in [fb73cfb](https://github.com/jdx/hk/commit/fb73cfb858626d6641a634bc434f526d62cddd71)
- newline width calculation by [@jdx](https://github.com/jdx) in [ba1af54](https://github.com/jdx/hk/commit/ba1af54ab895c0f8837281d9c6a9edb0c1ee56ce)
- immediately render on done by [@jdx](https://github.com/jdx) in [638b42b](https://github.com/jdx/hk/commit/638b42b098fce71a1f5aa61b7721fcefed7c387f)
- use colors when tty by [@jdx](https://github.com/jdx) in [f1087c0](https://github.com/jdx/hk/commit/f1087c0e6097e41ed937bee739fa3c8f951d99bd)
- prevent waiting endlessly by [@jdx](https://github.com/jdx) in [1d407ea](https://github.com/jdx/hk/commit/1d407eadc576c0404c09bcdb5d2283309bb4016e)
- bug with flush by [@jdx](https://github.com/jdx) in [1502af5](https://github.com/jdx/hk/commit/1502af550cd81887990a27521b244ae647cf8453)
- remove newline when no output by [@jdx](https://github.com/jdx) in [7a6677c](https://github.com/jdx/hk/commit/7a6677c7cb5854d6a95b191c0eb1e633572fdd0c)
- bug by [@jdx](https://github.com/jdx) in [1196444](https://github.com/jdx/hk/commit/1196444ed276d7b54e9f01c7d7ff974d0bcee846)
- ui by [@jdx](https://github.com/jdx) in [082c80d](https://github.com/jdx/hk/commit/082c80da90b2337dd81806128dd9b6da9daaead1)
- truncate by [@jdx](https://github.com/jdx) in [113d944](https://github.com/jdx/hk/commit/113d94427351b9403f99a27928526baafc3aa41a)
- ellipsis by [@jdx](https://github.com/jdx) in [a7d14b1](https://github.com/jdx/hk/commit/a7d14b150b174dae653a3aa6ff73c4b3ac7141f8)
- typo by [@jdx](https://github.com/jdx) in [9f773ca](https://github.com/jdx/hk/commit/9f773caccf7eff18aa1d226c9b3e8b5edbabc3bf)
- allow setting body and tweaked default interval by [@jdx](https://github.com/jdx) in [a2c9acb](https://github.com/jdx/hk/commit/a2c9acbb218a001181fc922b77689a4316efe85d)
- hanging on exit by [@jdx](https://github.com/jdx) in [daaa54c](https://github.com/jdx/hk/commit/daaa54cf02d1900d6df7486d9013aca7a69b1167)
- prevent overflows by [@jdx](https://github.com/jdx) in [a65700e](https://github.com/jdx/hk/commit/a65700e2133a3345f5da24e975139256aa960234)
- bug by [@jdx](https://github.com/jdx) in [95b8509](https://github.com/jdx/hk/commit/95b8509d08d12728c1467bdf3ea46b84589dac9b)
- bug with flush by [@jdx](https://github.com/jdx) in [09c385d](https://github.com/jdx/hk/commit/09c385d7878677660033090c2d57c87a00e1d48f)
- issue with flex truncation by [@jdx](https://github.com/jdx) in [9d513db](https://github.com/jdx/hk/commit/9d513dbb5de446bac5cddb879b5b212071256084)
- clx not stopping correctly by [@jdx](https://github.com/jdx) in [787f18f](https://github.com/jdx/hk/commit/787f18ff5cbc3f09ad83eb768eaac927324ba73a)
- bug with stashing unstaged files by [@jdx](https://github.com/jdx) in [94bef2b](https://github.com/jdx/hk/commit/94bef2b4c9424f5f9dd385f7676f5bb960b11eb0)
- bug with <clx:flex> tags appearing when they should not by [@jdx](https://github.com/jdx) in [1026ba0](https://github.com/jdx/hk/commit/1026ba00b16e5d0b8cf3e5eba50245eb32316e4e)

### 🚜 Refactor

- refactor by [@jdx](https://github.com/jdx) in [49c7391](https://github.com/jdx/hk/commit/49c7391fc59a215a09b33073b2625c5e2a6abdd7)
- refactor by [@jdx](https://github.com/jdx) in [7511fd5](https://github.com/jdx/hk/commit/7511fd5501dfc1ae5bd99e20653078daa57fe6c7)

### 📚 Documentation

- added CHANGELOG by [@jdx](https://github.com/jdx) in [7686b61](https://github.com/jdx/hk/commit/7686b616f0c988157da93d6781280def3086bc3c)

### 🧪 Testing

- enable logging in unit tests by [@jdx](https://github.com/jdx) in [8816a36](https://github.com/jdx/hk/commit/8816a36e23517998a02a04498694083aa9cdb52b)
- enable trace logging by [@jdx](https://github.com/jdx) in [c822c89](https://github.com/jdx/hk/commit/c822c89102fc0da975902a5ac016e0b29916c202)
- show coverage results in action output by [@jdx](https://github.com/jdx) in [e5cbbf6](https://github.com/jdx/hk/commit/e5cbbf6175e1b157c29e8af64eaaeba179aaa684)
- harden tests by [@jdx](https://github.com/jdx) in [c06063e](https://github.com/jdx/hk/commit/c06063e1aecc1719b87d44aee0bff9715dd9dd2a)

### 🔍 Other Changes

- **(hash)** debug logging by [@jdx](https://github.com/jdx) in [15ee85f](https://github.com/jdx/hk/commit/15ee85f9735bd27d6e0eb83b4d05fb24bd6074b1)
- add some trace logs to prevent flex tags by [@jdx](https://github.com/jdx) in [950bfe1](https://github.com/jdx/hk/commit/950bfe14329e6c1f4433544e8a436b364fcc175e)
- init by [@jdx](https://github.com/jdx) in [3394ee3](https://github.com/jdx/hk/commit/3394ee3eedcdc6c0d5f8fb512f42f4b9bdb0f621)
- added renovate by [@jdx](https://github.com/jdx) in [9e082bc](https://github.com/jdx/hk/commit/9e082bcde2ead25b42bf7739742ba5e432e8f5ad)
- added renovate by [@jdx](https://github.com/jdx) in [7be5bd8](https://github.com/jdx/hk/commit/7be5bd867c974f36c55f646e79264d5c0ce6ac88)
- wip by [@jdx](https://github.com/jdx) in [ee4b38a](https://github.com/jdx/hk/commit/ee4b38aa3e6e79992886bb4c6f5ed1c13749c684)
- added test mutex by [@jdx](https://github.com/jdx) in [159916e](https://github.com/jdx/hk/commit/159916e4a91b542f1d9fc3d080c1166846a01c50)
- added test mutex by [@jdx](https://github.com/jdx) in [5c4038a](https://github.com/jdx/hk/commit/5c4038a31823d5d6b34c90b9d9bc83c857b4323e)
- wip by [@jdx](https://github.com/jdx) in [85ccbd7](https://github.com/jdx/hk/commit/85ccbd76948f6812bfa48c9512e03f3399036f3e)
- wip by [@jdx](https://github.com/jdx) in [1e3871d](https://github.com/jdx/hk/commit/1e3871d434314e4bb81078fef98e66c7387166c4)
- wip by [@jdx](https://github.com/jdx) in [8990ca9](https://github.com/jdx/hk/commit/8990ca9dfeca1a2827c592b4858aaee1936039d0)
- wip by [@jdx](https://github.com/jdx) in [09f315a](https://github.com/jdx/hk/commit/09f315ae744c8ba314914a9f30decfd675b6b418)
- wip by [@jdx](https://github.com/jdx) in [bd50579](https://github.com/jdx/hk/commit/bd50579bb05f7d01c37faad32bf268ca5976e024)
- added regex by [@jdx](https://github.com/jdx) in [02951f5](https://github.com/jdx/hk/commit/02951f5f3409ee9cbb05142849b5c9b0691c66aa)
- keep miette@5 for now by [@jdx](https://github.com/jdx) in [f4b8cf0](https://github.com/jdx/hk/commit/f4b8cf088c0d154e14c96dcf77d7cc805e147c50)
- added process by [@jdx](https://github.com/jdx) in [45ec479](https://github.com/jdx/hk/commit/45ec4799dfc5bd198d4c824accc19aa89c89cfc9)
- wip by [@jdx](https://github.com/jdx) in [a328fd3](https://github.com/jdx/hk/commit/a328fd333f0676d7b1cf218d74c4934c9834d7a5)
- wip by [@jdx](https://github.com/jdx) in [54a1e7c](https://github.com/jdx/hk/commit/54a1e7cf72afd2982cd6806752658d91f1e44d9c)
- wip by [@jdx](https://github.com/jdx) in [4962f3c](https://github.com/jdx/hk/commit/4962f3c26ad86e77c9b9770edbbc7b2d9c3849d9)
- wip by [@jdx](https://github.com/jdx) in [f144cb8](https://github.com/jdx/hk/commit/f144cb886a18e3d4f76fc21c8c0279dba6262e25)
- wip by [@jdx](https://github.com/jdx) in [4e1c886](https://github.com/jdx/hk/commit/4e1c8867d81d13ea8b47d34b69ae1c3614867bf6)
- Merge pull request #5 from jdx/renovate/lock-file-maintenance by [@jdx](https://github.com/jdx) in [9453405](https://github.com/jdx/hk/commit/9453405db24e79f91890087ed5a74fe5fbf7267c)
- Merge pull request #9 from jdx/git by [@jdx](https://github.com/jdx) in [21e4030](https://github.com/jdx/hk/commit/21e403007c64e5b84c657188f86e2e9c23fbc2b4)
- added coverage by [@jdx](https://github.com/jdx) in [b717528](https://github.com/jdx/hk/commit/b7175281fd9f7da22afc800586d13773a056a5de)
- updated deps by [@jdx](https://github.com/jdx) in [f9a6669](https://github.com/jdx/hk/commit/f9a66699c83a11cc335e6045c39c2e33f92f7b90)
- updated deps by [@jdx](https://github.com/jdx) in [4af5ffa](https://github.com/jdx/hk/commit/4af5fface15b3d6a1ec3a51530b173e894b3c437)
- upgraded miette by [@jdx](https://github.com/jdx) in [fac2714](https://github.com/jdx/hk/commit/fac2714d643fbb1f365aa987c9e2027f323c8190)
- add hash as dependency of fslock by [@jdx](https://github.com/jdx) in [6ddc9f8](https://github.com/jdx/hk/commit/6ddc9f8354dcc2acaf3d5984520b33035e18b04f)
- rename fslock struct by [@jdx](https://github.com/jdx) in [da4efd3](https://github.com/jdx/hk/commit/da4efd3924f819a97a754d5041ef0595dc0c1128)
- rename fslock struct by [@jdx](https://github.com/jdx) in [be0c21a](https://github.com/jdx/hk/commit/be0c21a0a94560068af2cdc6a17e459ab3a9cb7e)
- must_use by [@jdx](https://github.com/jdx) in [3e189d8](https://github.com/jdx/hk/commit/3e189d835e99a97894c2214e10c2d9a61dc2a0af)
- lint issue by [@jdx](https://github.com/jdx) in [a1034e8](https://github.com/jdx/hk/commit/a1034e8effd4f1f529a83196672068e3bc1339b5)
- updated deps by [@jdx](https://github.com/jdx) in [37bb396](https://github.com/jdx/hk/commit/37bb396c2ba60eca3a46763e1330be209cc83540)
- Create LICENSE by [@jdx](https://github.com/jdx) in [39ef7b7](https://github.com/jdx/hk/commit/39ef7b7e4219d675fac481c6be86427ec21ed155)
- cargo up by [@jdx](https://github.com/jdx) in [8b642d8](https://github.com/jdx/hk/commit/8b642d8d8f247a3bb50c35700ae38a5d2b221655)
- cargo up by [@jdx](https://github.com/jdx) in [52f46ae](https://github.com/jdx/hk/commit/52f46ae76323b8336ade3f9bc55f52694952eeb9)
- always save cache by [@jdx](https://github.com/jdx) in [6914022](https://github.com/jdx/hk/commit/6914022392c4b8966659c7e982c014d05d61523d)
- set cargo include by [@jdx](https://github.com/jdx) in [9054498](https://github.com/jdx/hk/commit/9054498e198219d901ae4339debb83acc1513ddd)
- updated deps by [@jdx](https://github.com/jdx) in [b999c45](https://github.com/jdx/hk/commit/b999c45d06a83f2931841434a0e19577ac60e22c)
- fix cargo includes by [@jdx](https://github.com/jdx) in [0aa2b11](https://github.com/jdx/hk/commit/0aa2b1103214e6e2712faeac318e35b43240ef28)
- bump deps by [@jdx](https://github.com/jdx) in [7d09dee](https://github.com/jdx/hk/commit/7d09dee1112bdf7e9a19f33478c5c48e6a845121)
- remove -x by [@jdx](https://github.com/jdx) in [6170a27](https://github.com/jdx/hk/commit/6170a27a296a6bf97c7c11e85ae7e2b743e6e94c)
- added hk by [@jdx](https://github.com/jdx) in [3de8165](https://github.com/jdx/hk/commit/3de8165dc58f22bce0d03106642a079ebf20d310)
- added pkl by [@jdx](https://github.com/jdx) in [7da29a1](https://github.com/jdx/hk/commit/7da29a19b5c7757acfa2fa8cdc61fe370b10c081)
- updated deps by [@jdx](https://github.com/jdx) in [26d1e42](https://github.com/jdx/hk/commit/26d1e42f589d9d9436b51159472fcbb226b2d610)
- Update hk to v1.2.2 and fix clippy warnings by [@jdx](https://github.com/jdx) in [c69ddf5](https://github.com/jdx/hk/commit/c69ddf5a0a06ee47ff6859f4ea89582d7519b5d3)
- Enhance README with comprehensive documentation by [@jdx](https://github.com/jdx) in [96136de](https://github.com/jdx/hk/commit/96136dee9bf96498b44c45b9c9ccc7f2811c35f6)
- pin homedir to 0.3.5 for MSRV compatibility by [@jdx](https://github.com/jdx) in [d684d9c](https://github.com/jdx/hk/commit/d684d9c1f7c2fc9771797c6e316c77f28439b32a)
- cargo up by [@jdx](https://github.com/jdx) in [1254b65](https://github.com/jdx/hk/commit/1254b651730db5cf6e61d3d0b6ceebe86e8e5f8b)
- Merge remote-tracking branch 'xx/main' by [@jdx](https://github.com/jdx) in [7a08655](https://github.com/jdx/hk/commit/7a0865560bbceb900f3f2d034a59572215eca2a3)
- init by [@jdx](https://github.com/jdx) in [2846add](https://github.com/jdx/hk/commit/2846adda2803851e1c4f9d8dcc569b1ff35cdc8a)
- fix arc by [@jdx](https://github.com/jdx) in [0fbef92](https://github.com/jdx/hk/commit/0fbef92597b248e2c9c3363dc4cd532b0f86f546)
- downgrade edition by [@jdx](https://github.com/jdx) in [af773e2](https://github.com/jdx/hk/commit/af773e2195a8f12ee6ca5ccf3f6aaab69762676a)
- fix compilation on windows by [@jdx](https://github.com/jdx) in [d019567](https://github.com/jdx/hk/commit/d019567935f73106c51e389ab89cbb4bc6f7d8d7)
- v2 api by [@jdx](https://github.com/jdx) in [e456c39](https://github.com/jdx/hk/commit/e456c398d376548396896105cd6c22372fda4e42)
- added builder by [@jdx](https://github.com/jdx) in [7f56868](https://github.com/jdx/hk/commit/7f5686814e21dbbe9af79dfd8a5aa0542ac17dfc)
- wip by [@jdx](https://github.com/jdx) in [deed786](https://github.com/jdx/hk/commit/deed786648aa82c0deb18398c3f1cc7ac905b0ec)
- wip by [@jdx](https://github.com/jdx) in [09c1bbb](https://github.com/jdx/hk/commit/09c1bbb6c97fd10e9602d5e16a6b8f6c7a1225c8)
- wip by [@jdx](https://github.com/jdx) in [c5490e5](https://github.com/jdx/hk/commit/c5490e57d51bc82c334b26b3d2a4dac89bff8587)
- wip by [@jdx](https://github.com/jdx) in [24f1d78](https://github.com/jdx/hk/commit/24f1d78cffa923d307e5c9767be271c971afe8fb)
- wip by [@jdx](https://github.com/jdx) in [20cf15f](https://github.com/jdx/hk/commit/20cf15f5a549e83e2752c587aa52b4d15b617a57)
- wip by [@jdx](https://github.com/jdx) in [7a113c0](https://github.com/jdx/hk/commit/7a113c0ac92172094bfd58c695146f4485b79a53)
- tweak ui with pending by [@jdx](https://github.com/jdx) in [88f38e0](https://github.com/jdx/hk/commit/88f38e0b98be1afd47784d26bf9a56cffd38716f)
- updated deps by [@jdx](https://github.com/jdx) in [e75148f](https://github.com/jdx/hk/commit/e75148f994db5691a2f7dab70d9095f55f4af374)
- cargo fmt by [@jdx](https://github.com/jdx) in [32dd2ee](https://github.com/jdx/hk/commit/32dd2ee5aece134fdf1f0e5db8970d0a6355b8ef)
- ci by [@jdx](https://github.com/jdx) in [b5728c4](https://github.com/jdx/hk/commit/b5728c447d6cd743e0c0ad2c4961e25118eb267e)
- msrv by [@jdx](https://github.com/jdx) in [e8aa4d1](https://github.com/jdx/hk/commit/e8aa4d16a2ad8a43c169f29437c2f75735c8dcc2)
- bump deps by [@jdx](https://github.com/jdx) in [ce3e04f](https://github.com/jdx/hk/commit/ce3e04f2070d71d19c5d45850082c3f2785bca5f)
- add some trace logs to prevent flex tags by [@jdx](https://github.com/jdx) in [e183500](https://github.com/jdx/hk/commit/e1835004e75b83ea254478a0afd8f39faeb7d709)
- Merge remote-tracking branch 'clx/main' by [@jdx](https://github.com/jdx) in [80638a0](https://github.com/jdx/hk/commit/80638a0b732541aace88766b32c16169821f5f2a)
- cargo build by [@jdx](https://github.com/jdx) in [f4eb5a3](https://github.com/jdx/hk/commit/f4eb5a3a254a39c85fded92acf7fa8e4326e45e5)
- pull subtrees by [@jdx](https://github.com/jdx) in [abe3cc1](https://github.com/jdx/hk/commit/abe3cc15180e4d13c17d81566bd23e01dbdc4c7f)

### 📦️ Dependency Updates

- update actions/checkout action to v4 by [@renovate[bot]](https://github.com/renovate[bot]) in [6a0fa0f](https://github.com/jdx/hk/commit/6a0fa0f1d9ec5f3d4d18dd38eeb487519b81952f)
- update rust crate miette to v6 by [@renovate[bot]](https://github.com/renovate[bot]) in [1f70021](https://github.com/jdx/hk/commit/1f70021a717f6d859bfc8ca9e0147a85b9f41b69)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [310bfb5](https://github.com/jdx/hk/commit/310bfb5c3121f92659afc22d1c0dec8b4867bb61)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [bd0ea32](https://github.com/jdx/hk/commit/bd0ea3231a32a7edb1e80e83f6490909a4affd49)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [2be2f99](https://github.com/jdx/hk/commit/2be2f996659c786d9c2441c944de1d924afc1ba3)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [cd92e4d](https://github.com/jdx/hk/commit/cd92e4dd3e36b0153380c01c6f3b9b886d4956fb)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [ed553a2](https://github.com/jdx/hk/commit/ed553a2b1db8cce9c64e2889147c55cc0d5a32b8)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [f85ab52](https://github.com/jdx/hk/commit/f85ab52ad70c3ea196ae18f21550187f6a36dd36)
- update rust crate thiserror to v1.0.60 by [@renovate[bot]](https://github.com/renovate[bot]) in [050eb7a](https://github.com/jdx/hk/commit/050eb7a131cb7c2c2eb9b71f999ab5166350f8e7)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [55f3903](https://github.com/jdx/hk/commit/55f3903c1e98b98607992d5adc9d4a969b33ad92)
- update rust crate thiserror to v1.0.61 by [@renovate[bot]](https://github.com/renovate[bot]) in [34de9af](https://github.com/jdx/hk/commit/34de9af29d9b7f65c398cfd4d0e993a5dfddba09)
- update rust crate insta to v1.39.0 by [@renovate[bot]](https://github.com/renovate[bot]) in [efff934](https://github.com/jdx/hk/commit/efff934023c71d79abf138055f6d69b477a32e27)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [9fbbb25](https://github.com/jdx/hk/commit/9fbbb258d7e0f3aaabc12da1dc0352cbd250a467)
- update rust crate zip to v2.1.2 by [@renovate[bot]](https://github.com/renovate[bot]) in [8486a44](https://github.com/jdx/hk/commit/8486a44c5af5d2ea976953aa44b792c1377aec52)
- update rust crate tokio to v1.38.0 by [@renovate[bot]](https://github.com/renovate[bot]) in [2a35642](https://github.com/jdx/hk/commit/2a35642a6e09a609cb48356b88cbecd12775c60d)
- update rust crate regex to v1.10.5 by [@renovate[bot]](https://github.com/renovate[bot]) in [b8f4a98](https://github.com/jdx/hk/commit/b8f4a98070270f01036e90faa4f05256a641fe3e)
- update rust crate tar to v0.4.41 by [@renovate[bot]](https://github.com/renovate[bot]) in [6ec1ed3](https://github.com/jdx/hk/commit/6ec1ed361d5c391bce45cda8d540c2daaf2bccd6)
- update rust crate zip to v2.1.3 by [@renovate[bot]](https://github.com/renovate[bot]) in [1a914b1](https://github.com/jdx/hk/commit/1a914b13f3d87ad64314659a5278f021e5b8d2bb)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [480b146](https://github.com/jdx/hk/commit/480b146e480360cfe2cf06bf3d1bc106ef933edc)
- update rust crate reqwest to v0.12.5 by [@renovate[bot]](https://github.com/renovate[bot]) in [d587a95](https://github.com/jdx/hk/commit/d587a954fc97fbb9349c130632c4ab6b5c564b86)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [d8015c8](https://github.com/jdx/hk/commit/d8015c8787d009de1b6d50f931970daf87d05165)
- update rust crate log to v0.4.22 by [@renovate[bot]](https://github.com/renovate[bot]) in [09db21e](https://github.com/jdx/hk/commit/09db21e7fdee794e19bcddbc4db959d9219800e7)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [ae2042d](https://github.com/jdx/hk/commit/ae2042d9b6a7ca81a0795f253d3fd4c0a2b1b5dd)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [483615b](https://github.com/jdx/hk/commit/483615b1509d7baa9852b485033687f233f2c6f8)
- update rust crate thiserror to v1.0.62 by [@renovate[bot]](https://github.com/renovate[bot]) in [114479f](https://github.com/jdx/hk/commit/114479f5cc25d9ac3ecb89612679a500a4b87015)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [ef7d03e](https://github.com/jdx/hk/commit/ef7d03e59a2f734f43c9f77344a2e4a493a695f1)
- update rust crate thiserror to v1.0.63 by [@renovate[bot]](https://github.com/renovate[bot]) in [864e4eb](https://github.com/jdx/hk/commit/864e4ebd062300528d0245c2c0eb9cdbd1eafa67)
- update rust crate tokio to v1.38.1 by [@renovate[bot]](https://github.com/renovate[bot]) in [861fc6e](https://github.com/jdx/hk/commit/861fc6e8d81063a0062873b43d87c27461b99269)
- update rust crate zip to v2.1.5 by [@renovate[bot]](https://github.com/renovate[bot]) in [7705d6d](https://github.com/jdx/hk/commit/7705d6de94c074b952719c220f4838414b31ba6c)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [559a5b9](https://github.com/jdx/hk/commit/559a5b95e7a1cfd8eaf64dcd458a6ed9a2dd368f)
- update rust crate env_logger to v0.11.5 by [@renovate[bot]](https://github.com/renovate[bot]) in [0fab118](https://github.com/jdx/hk/commit/0fab1185cd663768a262f4ed2b42364c5c3c66f3)
- update rust crate tokio to v1.39.2 by [@renovate[bot]](https://github.com/renovate[bot]) in [e87b0a9](https://github.com/jdx/hk/commit/e87b0a96c00a7de0be7249d109a74f85a507b6ec)
- lock file maintenance by [@renovate[bot]](https://github.com/renovate[bot]) in [016724c](https://github.com/jdx/hk/commit/016724c80145f73c618faa61dcfddc62e6d1d243)
- update rust crate flate2 to v1.0.31 by [@renovate[bot]](https://github.com/renovate[bot]) in [31f950f](https://github.com/jdx/hk/commit/31f950f8dd3d675921749c8479ffd513a300e368)
- update rust crate regex to v1.10.6 by [@renovate[bot]](https://github.com/renovate[bot]) in [19c16e4](https://github.com/jdx/hk/commit/19c16e4e3b65eb25c6a3318a3cd82acbf1326930)
- update rust crate filetime to v0.2.24 by [@renovate[bot]](https://github.com/renovate[bot]) in [1cc311d](https://github.com/jdx/hk/commit/1cc311decd62a257468ffcaea881e559e06053a4)
- update rust crate zip to v2.1.6 by [@renovate[bot]](https://github.com/renovate[bot]) in [da4dc9e](https://github.com/jdx/hk/commit/da4dc9e1b1be22291df431e8bf86cba2003c25e3)
- update rust crate flate2 to v1.0.33 by [@renovate[bot]](https://github.com/renovate[bot]) in [e0307db](https://github.com/jdx/hk/commit/e0307dbd75dfd860196fc36468eb4f1fac33e70c)
- update rust crate reqwest to v0.12.7 by [@renovate[bot]](https://github.com/renovate[bot]) in [efb508e](https://github.com/jdx/hk/commit/efb508e915081d9f126bff5070b29271ea2fe985)
- update rust crate pretty_assertions to v1.4.1 by [@renovate[bot]](https://github.com/renovate[bot]) in [443d59e](https://github.com/jdx/hk/commit/443d59ee805676bc03cd85d7e6e1bd0cfc602c2d)
- update rust crate filetime to v0.2.25 by [@renovate[bot]](https://github.com/renovate[bot]) in [6703634](https://github.com/jdx/hk/commit/67036349270bcefd64f4d2ee7b9415250871d1b2)
- update rust crate flate2 to v1.0.34 by [@renovate[bot]](https://github.com/renovate[bot]) in [ee64839](https://github.com/jdx/hk/commit/ee6483983d1c279fed3d7b11c5c563732a4fcf35)
- update rust crate tar to v0.4.42 by [@renovate[bot]](https://github.com/renovate[bot]) in [b9143b9](https://github.com/jdx/hk/commit/b9143b97874c3062fa9c3cf009481f85981ad287)
- update rust crate homedir to v0.3.4 by [@renovate[bot]](https://github.com/renovate[bot]) in [ebc99c5](https://github.com/jdx/hk/commit/ebc99c5b77f91572cb498d37ea52419006edc181)
- update rust crate reqwest to v0.12.8 by [@renovate[bot]](https://github.com/renovate[bot]) in [d460622](https://github.com/jdx/hk/commit/d46062296275cdfd11717b3cbdb7c297bcc3c2e4)
- update rust crate bzip2 to 0.5 by [@renovate[bot]](https://github.com/renovate[bot]) in [7c6d784](https://github.com/jdx/hk/commit/7c6d7843d94a018b51db0e5d12c16a5a77c30bdf)

### New Contributors

- @aniaan made their first contribution
- @acesyde made their first contribution
- @renovate[bot] made their first contribution

## [1.7.1](https://github.com/jdx/hk/compare/v1.7.0..v1.7.1) - 2025-08-18

### 🐛 Bug Fixes

- clx not stopping correctly by [@jdx](https://github.com/jdx) in [#158](https://github.com/jdx/hk/pull/158)
- clean up output for missing-profile warnings by [@jdx](https://github.com/jdx) in [#157](https://github.com/jdx/hk/pull/157)

### 🔍 Other Changes

- fix duplicate Builtins.pkl files by [@jdx](https://github.com/jdx) in [2785dc6](https://github.com/jdx/hk/commit/2785dc634c155cbec4e5d120fa12beaaf320aa68)

## [1.7.0](https://github.com/jdx/hk/compare/v1.6.0..v1.7.0) - 2025-08-17

### 🚀 Features

- make stderr display in progress bars configurable by [@jdx](https://github.com/jdx) in [#155](https://github.com/jdx/hk/pull/155)
- cancellations by [@jdx](https://github.com/jdx) in [700d252](https://github.com/jdx/hk/commit/700d2522453537db949b513ba01738e74bd880e6)
- convert xx, clx, and ensembler to git subtrees by [@jdx](https://github.com/jdx) in [3a7b6be](https://github.com/jdx/hk/commit/3a7b6be02a26289fb12c37eb9f57057278713e7e)
- make stderr display in progress bars configurable by [@jdx](https://github.com/jdx) in [b3e7b2e](https://github.com/jdx/hk/commit/b3e7b2e06bf68d40bec8ec81053c3676b7e39767)

### 🐛 Bug Fixes

- properly display aborted steps when fail-fast triggers by [@jdx](https://github.com/jdx) in [#154](https://github.com/jdx/hk/pull/154)
- stdout/stderr output by [@jdx](https://github.com/jdx) in [e10f19d](https://github.com/jdx/hk/commit/e10f19dd69e93c2e704cccf94c38060d66342df1)
- return result information in error by [@jdx](https://github.com/jdx) in [5ae9b15](https://github.com/jdx/hk/commit/5ae9b151869a0976da5455ee0487c78fc153b1bc)
- clx v2 by [@jdx](https://github.com/jdx) in [0eefaa2](https://github.com/jdx/hk/commit/0eefaa21944f5175bed94d2dc7f31cfccd95831f)
- clx v2 by [@jdx](https://github.com/jdx) in [511732b](https://github.com/jdx/hk/commit/511732b0fabfc0ead026509a7caf1579600f6c05)
- added combined_output to result by [@jdx](https://github.com/jdx) in [c5ab404](https://github.com/jdx/hk/commit/c5ab404092c36f9c30a42f096f23622c0c2e7cdd)
- errexit trimming by [@jdx](https://github.com/jdx) in [d3942bf](https://github.com/jdx/hk/commit/d3942bf5f6c81dbb77e1f9fd6122f922b0c5d785)
- ensure stdin/out/err gets flushed by [@jdx](https://github.com/jdx) in [43fcea0](https://github.com/jdx/hk/commit/43fcea0058d9254f05d2dde3668a2e959065cd29)

### 🧪 Testing

- fix example by [@jdx](https://github.com/jdx) in [d5b8475](https://github.com/jdx/hk/commit/d5b8475c4713d6466f9ef288b826f7bd8de55886)

### 🔍 Other Changes

- init by [@jdx](https://github.com/jdx) in [7cf57f9](https://github.com/jdx/hk/commit/7cf57f9898103c47db37df6b5a2acd71055f61c4)
- async by [@jdx](https://github.com/jdx) in [79a0b11](https://github.com/jdx/hk/commit/79a0b118861201e06249186340ee1a34ce901215)
- move ui stuff to clx crate by [@jdx](https://github.com/jdx) in [474658a](https://github.com/jdx/hk/commit/474658adda35db9df515e6c210e1177e8037b3e5)
- remove clx exports by [@jdx](https://github.com/jdx) in [dfd2aed](https://github.com/jdx/hk/commit/dfd2aedf1788c9cbcc81ab89834cf0831f942573)
- wip by [@jdx](https://github.com/jdx) in [1a4d885](https://github.com/jdx/hk/commit/1a4d885c7c9119f4f4e8e6ad98d82a11b2b031c5)
- fix compilation on windows by [@jdx](https://github.com/jdx) in [ea22c95](https://github.com/jdx/hk/commit/ea22c95b54427cc9bb94450036903f64f2aa143e)
- clx v2 by [@jdx](https://github.com/jdx) in [befab5a](https://github.com/jdx/hk/commit/befab5ab29d60832e08dd30305fd4997c33ebe0f)
- clx v2 by [@jdx](https://github.com/jdx) in [293a5b2](https://github.com/jdx/hk/commit/293a5b28929af56bae93267285f08f62ab697a91)
- use message by [@jdx](https://github.com/jdx) in [56ec6a9](https://github.com/jdx/hk/commit/56ec6a961c948dbff09602727d5078061108c2af)
- wip by [@jdx](https://github.com/jdx) in [f77cdd4](https://github.com/jdx/hk/commit/f77cdd47a7bec5f380874d23f750c8ad219f1f00)
- wip by [@jdx](https://github.com/jdx) in [588cb64](https://github.com/jdx/hk/commit/588cb64f46822b5fd476c6af877b35c00c0af641)
- stdout by [@jdx](https://github.com/jdx) in [f255e1c](https://github.com/jdx/hk/commit/f255e1c26cec4e452dc07f0c0992d952212ec6d3)
- fix example by [@jdx](https://github.com/jdx) in [24e2be9](https://github.com/jdx/hk/commit/24e2be9c258a93fcdcb2e41dfa415e01bd756b63)
- box up ScriptFailed by [@jdx](https://github.com/jdx) in [768d991](https://github.com/jdx/hk/commit/768d99128375eae1afd3992d515f77dc0c5ffbbc)
- ci by [@jdx](https://github.com/jdx) in [47b9515](https://github.com/jdx/hk/commit/47b9515a9628df99360a862080f55363387c3767)
- set cargo includes by [@jdx](https://github.com/jdx) in [80ef27b](https://github.com/jdx/hk/commit/80ef27be0135ec82faddb5f2b056f178643ecfb9)
- bump deps by [@jdx](https://github.com/jdx) in [587eb15](https://github.com/jdx/hk/commit/587eb15c1027cf757834e27b410c861edcdc57eb)
- Merge remote-tracking branch 'ensembler/main' by [@jdx](https://github.com/jdx) in [340d0de](https://github.com/jdx/hk/commit/340d0de673297c0003ab842e49d148ef994b7b0b)

## [1.6.0](https://github.com/jdx/hk/compare/v1.5.0..v1.6.0) - 2025-08-16

### 🚀 Features

- add interactive field to JSON timing report by [@jdx](https://github.com/jdx) in [#143](https://github.com/jdx/hk/pull/143)
- added report property to hooks by [@jdx](https://github.com/jdx) in [#145](https://github.com/jdx/hk/pull/145)
- display message when steps are skipped by [@jdx](https://github.com/jdx) in [#146](https://github.com/jdx/hk/pull/146)
- convert xx, clx, and ensembler to git subtrees by [@jdx](https://github.com/jdx) in [aa87ee3](https://github.com/jdx/hk/commit/aa87ee35b1d81277212253070865f06fc06b0a87)
- add configurable skip message visibility by [@jdx](https://github.com/jdx) in [#151](https://github.com/jdx/hk/pull/151)
- allow hiding warnings by [@jdx](https://github.com/jdx) in [#153](https://github.com/jdx/hk/pull/153)

### 🐛 Bug Fixes

- libgit2 issue with merging stash diffs by [@jdx](https://github.com/jdx) in [8e1de78](https://github.com/jdx/hk/commit/8e1de7808b0c46b8d0d3ed99bb99be3ac26f672a)
- bug with truncation of progress by [@jdx](https://github.com/jdx) in [5c81a0c](https://github.com/jdx/hk/commit/5c81a0c2161ad4f622889167bae16f7e25230d59)
- update release-plz script for git subtrees by [@jdx](https://github.com/jdx) in [b55134c](https://github.com/jdx/hk/commit/b55134c8c5081b57f93b049f59f6e85a32fb9a39)
- vendor libgit2 by [@jdx](https://github.com/jdx) in [251ff96](https://github.com/jdx/hk/commit/251ff96959cb0934504ec6dc7c31a05e427e793f)

### 🔍 Other Changes

- **(mise)** restructure tasks, add dev alias, and parallelize bats tests by [@jdx](https://github.com/jdx) in [#150](https://github.com/jdx/hk/pull/150)
- update cargo deps by [@jdx](https://github.com/jdx) in [#148](https://github.com/jdx/hk/pull/148)
- update cargo deps by [@jdx](https://github.com/jdx) in [#149](https://github.com/jdx/hk/pull/149)
- mise bump by [@jdx](https://github.com/jdx) in [#147](https://github.com/jdx/hk/pull/147)
- mise.lock by [@jdx](https://github.com/jdx) in [b14839b](https://github.com/jdx/hk/commit/b14839b5fbe33d02fe6799fc6fdef1973a080ed7)
- add CLAUDE.md by [@jdx](https://github.com/jdx) in [f2a5083](https://github.com/jdx/hk/commit/f2a5083ec49f4575719cc28b9a9d835f8ac75e3c)
- remove test fixture by [@jdx](https://github.com/jdx) in [564612d](https://github.com/jdx/hk/commit/564612df078990dbc88c9f0e70629cb1d58bff67)
- Squashed 'xx/' content from commit afb8132 by [@jdx](https://github.com/jdx) in [73d78f8](https://github.com/jdx/hk/commit/73d78f808aba44b2a11cf9603e37da97943fa90e)
- Squashed 'clx/' content from commit e9f476e by [@jdx](https://github.com/jdx) in [f51c062](https://github.com/jdx/hk/commit/f51c06227c297e7040078121804e19574f780b62)
- Squashed 'ensembler/' content from commit 25e12c4 by [@jdx](https://github.com/jdx) in [34433b1](https://github.com/jdx/hk/commit/34433b193d847baf0746ec12e60b85b550c0c4d8)
- pin homedir to 0.3.5 for MSRV compatibility by [@jdx](https://github.com/jdx) in [f7e1f42](https://github.com/jdx/hk/commit/f7e1f42d6b86215201a7f06b23014fff4dbe5856)
- fix release-plz with subtrees by [@jdx](https://github.com/jdx) in [965753e](https://github.com/jdx/hk/commit/965753e98ff3aad5bfcab1a92aab515cca900a69)
- fix release-plz with subtrees by [@jdx](https://github.com/jdx) in [21475e3](https://github.com/jdx/hk/commit/21475e3f3ce659b637d5982dd69158adb274b2d8)

## [1.5.0](https://github.com/jdx/hk/compare/v1.4.0..v1.5.0) - 2025-08-14

### 🚀 Features

- json5 support for prettier builtin by [@tpansino](https://github.com/tpansino) in [#136](https://github.com/jdx/hk/pull/136)

### 🐛 Bug Fixes

- elixir steps named properly by [@paradox460](https://github.com/paradox460) in [#140](https://github.com/jdx/hk/pull/140)
- pkl builtin by [@tpansino](https://github.com/tpansino) in [#138](https://github.com/jdx/hk/pull/138)
- make glob, exclude, and stage relative to dir by [@jdx](https://github.com/jdx) in [#142](https://github.com/jdx/hk/pull/142)

### 🔍 Other Changes

- Prettier *.yml and *.md files by [@tpansino](https://github.com/tpansino) in [#141](https://github.com/jdx/hk/pull/141)

### New Contributors

- @tpansino made their first contribution in [#141](https://github.com/jdx/hk/pull/141)

## [1.4.0](https://github.com/jdx/hk/compare/v1.3.0..v1.4.0) - 2025-08-12

### 🚀 Features

- timing json report by [@jdx](https://github.com/jdx) in [#134](https://github.com/jdx/hk/pull/134)

### 🔍 Other Changes

- render during release-plz by [@jdx](https://github.com/jdx) in [a19fff8](https://github.com/jdx/hk/commit/a19fff8a706ba53397b7e234ab3274c1ccad4bd1)
- add usage to mise.toml by [@jdx](https://github.com/jdx) in [844df64](https://github.com/jdx/hk/commit/844df647e63467cab3191bdde92fa592ed0637c9)

## [1.3.0](https://github.com/jdx/hk/compare/v1.2.2..v1.3.0) - 2025-08-12

### 🚀 Features

- **(stash)** prefer unstaged contents on conflict; add tests by [@jdx](https://github.com/jdx) in [#133](https://github.com/jdx/hk/pull/133)
- Pkl Builtin by [@paradox460](https://github.com/paradox460) in [#127](https://github.com/jdx/hk/pull/127)
- Elixir builtins by [@paradox460](https://github.com/paradox460) in [#128](https://github.com/jdx/hk/pull/128)

### 🐛 Bug Fixes

- unsupported stage syntax in builtins by [@atty303](https://github.com/atty303) in [#132](https://github.com/jdx/hk/pull/132)

### New Contributors

- @atty303 made their first contribution in [#132](https://github.com/jdx/hk/pull/132)
- @paradox460 made their first contribution in [#128](https://github.com/jdx/hk/pull/128)

## [1.2.2](https://github.com/jdx/hk/compare/v1.2.1..v1.2.2) - 2025-07-21

### 🐛 Bug Fixes

- resolve file path issues when steps have different dir settings by [@jdx](https://github.com/jdx) in [#126](https://github.com/jdx/hk/pull/126)

### 🧪 Testing

- refactored tests into individual files by [@jdx](https://github.com/jdx) in [666c921](https://github.com/jdx/hk/commit/666c9217e957723264238ac60f86fd8cb2384727)

## [1.2.1](https://github.com/jdx/hk/compare/v1.2.0..v1.2.1) - 2025-07-09

### 🐛 Bug Fixes

- Mismatched stylelint pkl export #121 by [@bashandbone](https://github.com/bashandbone) in [#122](https://github.com/jdx/hk/pull/122)
- lint issues by [@jdx](https://github.com/jdx) in [92117b7](https://github.com/jdx/hk/commit/92117b7c52b36ac3fd42334389dea55d497355fb)
- scope files by `workspace_indicator` by [@babariviere](https://github.com/babariviere) in [#123](https://github.com/jdx/hk/pull/123)

### 📚 Documentation

- fix pkl syntax in configuration.md by [@smasato](https://github.com/smasato) in [#119](https://github.com/jdx/hk/pull/119)
- added CONTRIBUTING.md by [@jdx](https://github.com/jdx) in [4b43c1e](https://github.com/jdx/hk/commit/4b43c1ea7319d63fd7f0c73d579ca9bba27e3522)

### 🔍 Other Changes

- added release-plz action by [@jdx](https://github.com/jdx) in [761f8ad](https://github.com/jdx/hk/commit/761f8ad46b66690017da64744ab07e20433cb209)
- added cargo-edit by [@jdx](https://github.com/jdx) in [05aca24](https://github.com/jdx/hk/commit/05aca2440e70d9435dfa18f9c233ece899a41c6d)

### New Contributors

- @babariviere made their first contribution in [#123](https://github.com/jdx/hk/pull/123)
- @smasato made their first contribution in [#119](https://github.com/jdx/hk/pull/119)
- @bashandbone made their first contribution in [#122](https://github.com/jdx/hk/pull/122)

## [1.2.0](https://github.com/jdx/hk/compare/v1.1.2..v1.2.0) - 2025-06-13

### 🚀 Features

- added --no-progress flag by [@jdx](https://github.com/jdx) in [ffef92f](https://github.com/jdx/hk/commit/ffef92f27afac702bf37423286ad9a75b4cc0fc7)
- Add support for .hkrc.pkl user configuration file by [@ckilpatrick-stay-hydrated-call-your-mom](https://github.com/ckilpatrick-stay-hydrated-call-your-mom) in [#117](https://github.com/jdx/hk/pull/117)

### 🐛 Bug Fixes

- disable clippy progress bar by [@jdx](https://github.com/jdx) in [bc10730](https://github.com/jdx/hk/commit/bc1073049de367d8d2cd94af107c0ea33e7ce508)
- skip file enumeration in pre-push when deleting remote branches by [@markjaquith](https://github.com/markjaquith) in [#110](https://github.com/jdx/hk/pull/110)

### 📚 Documentation

- replace references to deprecated `hk generate` with `hk init` by [@betaboon](https://github.com/betaboon) in [#116](https://github.com/jdx/hk/pull/116)

### 🔍 Other Changes

- only build and deploy docs on the main jdx/hk repo by [@markjaquith](https://github.com/markjaquith) in [#111](https://github.com/jdx/hk/pull/111)
- Update pkl_introduction.md by [@jdx](https://github.com/jdx) in [7dbdeda](https://github.com/jdx/hk/commit/7dbdedad36fd5ae0b32f083758335247b172ee05)

### New Contributors

- @ckilpatrick-stay-hydrated-call-your-mom made their first contribution in [#117](https://github.com/jdx/hk/pull/117)
- @betaboon made their first contribution in [#116](https://github.com/jdx/hk/pull/116)

## [1.1.2](https://github.com/jdx/hk/compare/v1.1.1..v1.1.2) - 2025-05-25

### 🐛 Bug Fixes

- filename escaping by [@jdx](https://github.com/jdx) in [#103](https://github.com/jdx/hk/pull/103)
- use git merge-base to find common ancestor by [@jdx](https://github.com/jdx) in [#108](https://github.com/jdx/hk/pull/108)
- batch process shfmt by [@jdx](https://github.com/jdx) in [a802506](https://github.com/jdx/hk/commit/a802506631db1304388b8ffda3166a632a39a49a)
- shfmt check_list_files by [@jdx](https://github.com/jdx) in [e8aca63](https://github.com/jdx/hk/commit/e8aca6309d459a92aadf299798551cb2334f3c8b)
- Add missing node dependency to mise.toml by [@matiashf](https://github.com/matiashf) in [#104](https://github.com/jdx/hk/pull/104)

### 🧪 Testing

- test for deleted files by [@jdx](https://github.com/jdx) in [4a854ca](https://github.com/jdx/hk/commit/4a854ca44b3905d2d5ceaaf3ec6c0c9ee67a8c87)

### 🔍 Other Changes

- check out full repo for changelog generation by [@jdx](https://github.com/jdx) in [bdef823](https://github.com/jdx/hk/commit/bdef823cbea14837fc03f8a8b42b5d99d2b71dda)
- bump deps by [@jdx](https://github.com/jdx) in [e857656](https://github.com/jdx/hk/commit/e8576567b4e8199796befe47972cf60b2948049c)
- bump deps by [@jdx](https://github.com/jdx) in [1e0d870](https://github.com/jdx/hk/commit/1e0d87085b96f5497225c9ea5c33a50acaaf140f)
- Update shellcheck.pkl by [@jdx](https://github.com/jdx) in [e67de40](https://github.com/jdx/hk/commit/e67de4099539ad25a283effb74e6fa09898a9d5b)

### New Contributors

- @matiashf made their first contribution in [#104](https://github.com/jdx/hk/pull/104)

## [1.1.1](https://github.com/jdx/hk/compare/v1.1.0..v1.1.1) - 2025-05-16

### 🐛 Bug Fixes

- _duplicate type json cache warning by [@jdx](https://github.com/jdx) in [#99](https://github.com/jdx/hk/pull/99)
- ensure unstaged/untracked changed are used with --all by [@jdx](https://github.com/jdx) in [#100](https://github.com/jdx/hk/pull/100)

### 🔍 Other Changes

- clippy by [@jdx](https://github.com/jdx) in [5823c5a](https://github.com/jdx/hk/commit/5823c5ac76cb6e8b71d5312c212f2b8a7e9ef04c)
- clippy by [@jdx](https://github.com/jdx) in [a5df810](https://github.com/jdx/hk/commit/a5df81085304e2fb25fac2f6261fe74fda5e12c1)

## [1.1.0](https://github.com/jdx/hk/compare/v1.0.0..v1.1.0) - 2025-05-14

### 🚀 Features

- added builtins command by [@jdx](https://github.com/jdx) in [#89](https://github.com/jdx/hk/pull/89)
- add HK_STASH_UNTRACKED option by [@jdx](https://github.com/jdx) in [e47e309](https://github.com/jdx/hk/commit/e47e309cdfd24fc104fa100d8e6d0c0a0b7df8fa)
- add shell config by [@jdx](https://github.com/jdx) in [#92](https://github.com/jdx/hk/pull/92)

### 🐛 Bug Fixes

- use --reject flag with `git apply` by [@jdx](https://github.com/jdx) in [1cca76d](https://github.com/jdx/hk/commit/1cca76dad3c2fdac0ada4590883844fd2ae660b2)
- consistently default to git for stashing by [@jdx](https://github.com/jdx) in [494db6c](https://github.com/jdx/hk/commit/494db6ce0d3f42343bc9cceaf608ae28ff8b7f1e)

### 📚 Documentation

- tweak by [@jdx](https://github.com/jdx) in [4f23f61](https://github.com/jdx/hk/commit/4f23f6106e5435a2be413f0d909749bf45d26589)
- sidebar by [@jdx](https://github.com/jdx) in [48555c9](https://github.com/jdx/hk/commit/48555c96ef5870d7285b39df8104adf3f0951c1c)
- mention other hooks are supported by [@jdx](https://github.com/jdx) in [a39ce48](https://github.com/jdx/hk/commit/a39ce48ce0f3dc9ddbc52f438937614b53b62406)
- explain workspace_indicator better by [@jdx](https://github.com/jdx) in [006ee7f](https://github.com/jdx/hk/commit/006ee7f06d8269016472de1c8b14a9d0466f0b2f)

### 🔍 Other Changes

- brew autobump by [@jdx](https://github.com/jdx) in [bb70806](https://github.com/jdx/hk/commit/bb708067620bbe6ada6204171690f0057f1c152f)
- fix git cliff generation by [@jdx](https://github.com/jdx) in [b244f29](https://github.com/jdx/hk/commit/b244f292e89ff328df60c43fab20a83cf4ebc565)
- fix git cliff generation by [@jdx](https://github.com/jdx) in [56f8e65](https://github.com/jdx/hk/commit/56f8e65b7ea57d9f0baaa8b61e14a8b9cfc1eed1)
- clean up cross building by [@jdx](https://github.com/jdx) in [d752e6e](https://github.com/jdx/hk/commit/d752e6e30074397e2ca20e70c1c5ffed4c9e6537)
- Make `hk run` show `run` help instead of crashing by [@markjaquith](https://github.com/markjaquith) in [#95](https://github.com/jdx/hk/pull/95)
- added semantic-pr-lintt by [@jdx](https://github.com/jdx) in [#96](https://github.com/jdx/hk/pull/96)
- define build.rs by [@jdx](https://github.com/jdx) in [bf28f52](https://github.com/jdx/hk/commit/bf28f529499e033e71bc5f63305ca107a1473b53)
- define build.rs by [@jdx](https://github.com/jdx) in [91576c8](https://github.com/jdx/hk/commit/91576c823884bfe9dca4f4e8d5692a4e7115c9f1)

### New Contributors

- @markjaquith made their first contribution in [#95](https://github.com/jdx/hk/pull/95)

## [1.0.0](https://github.com/jdx/hk/compare/v0.8.5..v1.0.0) - 2025-04-26

### 🚀 Features

- groups by [@jdx](https://github.com/jdx) in [c445773](https://github.com/jdx/hk/commit/c44577332aa24e481845833038877c01295520a4)
- newlines builtin by [@jdx](https://github.com/jdx) in [5ec47a1](https://github.com/jdx/hk/commit/5ec47a1e45f84845962328d892332cad2d9a6dd7)

### 🐛 Bug Fixes

- git tweaks by [@jdx](https://github.com/jdx) in [e4ee0ec](https://github.com/jdx/hk/commit/e4ee0ec6c24ca9b301d4e740e9cb443d7fa1885e)

### 📚 Documentation

- about improvements by [@jdx](https://github.com/jdx) in [1793831](https://github.com/jdx/hk/commit/1793831d33fc8e6b878d5d8316bb03bf0c85ffe3)
- docs by [@jdx](https://github.com/jdx) in [b334019](https://github.com/jdx/hk/commit/b3340195f4e527c36a48fcd0b863567a149f4fbb)
- remove logo by [@jdx](https://github.com/jdx) in [e3ce01b](https://github.com/jdx/hk/commit/e3ce01b8404ebf26d77732d0859fb66e6a808b96)
- hk init by [@jdx](https://github.com/jdx) in [94c5557](https://github.com/jdx/hk/commit/94c555717048314178deb9eeed46492c3635d6ab)
- configuration by [@jdx](https://github.com/jdx) in [1624bbd](https://github.com/jdx/hk/commit/1624bbdab0f561412e38db75703d4fdc69c285ec)
- configuration by [@jdx](https://github.com/jdx) in [3935756](https://github.com/jdx/hk/commit/3935756f84e506f496bcd1902da97dc0bb3f2498)

### 🔍 Other Changes

- --plan stub by [@jdx](https://github.com/jdx) in [5d4184c](https://github.com/jdx/hk/commit/5d4184cbee22b4ff9587e69b07f0a03d2ff65f63)
- implemented more of --plan by [@jdx](https://github.com/jdx) in [5074e0d](https://github.com/jdx/hk/commit/5074e0dc27378ea48b60a7a5b47b103e1042e636)
- add release notes by [@jdx](https://github.com/jdx) in [6e6fc22](https://github.com/jdx/hk/commit/6e6fc2203b7ee2d709ce3f22c9067f744908b6b0)
- add brew bump by [@jdx](https://github.com/jdx) in [3e5bce8](https://github.com/jdx/hk/commit/3e5bce85e3e960ec739083a22216013ba5a81a29)

## [0.8.5](https://github.com/jdx/hk/compare/v0.8.4..v0.8.5) - 2025-04-23

### 🐛 Bug Fixes

- non-libgit2 restore fix by [@jdx](https://github.com/jdx) in [600fe48](https://github.com/jdx/hk/commit/600fe488f5f2795573cfd55838cc540f8610cb64)

## [0.8.4](https://github.com/jdx/hk/compare/v0.8.3..v0.8.4) - 2025-04-23

### 🚀 Features

- added `HK_FAIL_FAST` by [@jdx](https://github.com/jdx) in [4ba0047](https://github.com/jdx/hk/commit/4ba00473efa924e99221cb9c17ae7b176e55bfe9)
- allow --from-ref without --to-ref by [@jdx](https://github.com/jdx) in [be42e50](https://github.com/jdx/hk/commit/be42e500b976deefedfa2c222070a5b41e1d7b9d)

### 🐛 Bug Fixes

- correct run/check syntax by [@jdx](https://github.com/jdx) in [18e4a2c](https://github.com/jdx/hk/commit/18e4a2c73c507521c9c5b3919af0f072ade8743f)
- simplify init syntax by [@jdx](https://github.com/jdx) in [89987ab](https://github.com/jdx/hk/commit/89987ab1471934b782361a3efc29c8e280839879)
- set stage property on builtins by [@jdx](https://github.com/jdx) in [bfc94a9](https://github.com/jdx/hk/commit/bfc94a9d8f9f109fe6bd8b6489ad35b53571adfb)
- canonicalize warning by [@jdx](https://github.com/jdx) in [8fa9095](https://github.com/jdx/hk/commit/8fa9095ce4fd2add90d94e494265048d93fef85d)

### 📚 Documentation

- docs by [@jdx](https://github.com/jdx) in [f6fe107](https://github.com/jdx/hk/commit/f6fe1076c9223629386a41422bc87395920e6a64)
- docs by [@jdx](https://github.com/jdx) in [b22cedf](https://github.com/jdx/hk/commit/b22cedf27128737f3c749727e4e9ec6d29ff868c)
- docs by [@jdx](https://github.com/jdx) in [2d909dc](https://github.com/jdx/hk/commit/2d909dc2fbdc87d27f7dece402825451523ef2bf)

## [0.8.3](https://github.com/jdx/hk/compare/v0.8.2..v0.8.3) - 2025-04-22

### 🔍 Other Changes

- enable cross for building by [@jdx](https://github.com/jdx) in [69fbac1](https://github.com/jdx/hk/commit/69fbac1ae892b26aea967f38192f65cf43ae53c3)
- setup GHA for dry run releases by [@jdx](https://github.com/jdx) in [3660565](https://github.com/jdx/hk/commit/366056564d5648e409a505915fe9545ac4cabd04)
- default pkl version in release dry run by [@jdx](https://github.com/jdx) in [e65881b](https://github.com/jdx/hk/commit/e65881b30459cba9aff7aba27cbe24678ba44aba)
- use cross for linux-arm64 by [@jdx](https://github.com/jdx) in [12acb99](https://github.com/jdx/hk/commit/12acb99869813d001b6e50526811e044cefc6499)

## [0.8.2](https://github.com/jdx/hk/compare/v0.8.1..v0.8.2) - 2025-04-18

### 🐛 Bug Fixes

- bug by [@jdx](https://github.com/jdx) in [7a94c4a](https://github.com/jdx/hk/commit/7a94c4ab456ec25a0916ad9217f41f0d7758c89f)

## [0.8.1](https://github.com/jdx/hk/compare/v0.8.0..v0.8.1) - 2025-04-18

### 🐛 Bug Fixes

- progress bar completion by [@jdx](https://github.com/jdx) in [f250f04](https://github.com/jdx/hk/commit/f250f04fd7a52ecf5757c1070e904947fde922a6)

### 📚 Documentation

- cli docs and completions by [@jdx](https://github.com/jdx) in [0ca531d](https://github.com/jdx/hk/commit/0ca531da41f772397a17e93b4f633010d46c6d22)

### 🔍 Other Changes

- bump clx by [@jdx](https://github.com/jdx) in [34664a8](https://github.com/jdx/hk/commit/34664a812d0686aaf49e7670e051b290d4683976)

## [0.8.0](https://github.com/jdx/hk/compare/v0.7.5..v0.8.0) - 2025-04-17

### 🚀 Features

- simplify steps to only have 1 type by [@jdx](https://github.com/jdx) in [#74](https://github.com/jdx/hk/pull/74)
- pkl updates by [@jdx](https://github.com/jdx) in [#77](https://github.com/jdx/hk/pull/77)
- allow adding files mid-run by [@jdx](https://github.com/jdx) in [#83](https://github.com/jdx/hk/pull/83)
- cond by [@jdx](https://github.com/jdx) in [#84](https://github.com/jdx/hk/pull/84)

### 🐛 Bug Fixes

- make hk work with `git commit -am` by [@jdx](https://github.com/jdx) in [#76](https://github.com/jdx/hk/pull/76)
- hide group unless they have name by [@jdx](https://github.com/jdx) in [5eb9c8a](https://github.com/jdx/hk/commit/5eb9c8ab25ab26fe1bac3d7209c20c647d81f2c8)
- staging new files by [@jdx](https://github.com/jdx) in [#85](https://github.com/jdx/hk/pull/85)
- things by [@jdx](https://github.com/jdx) in [4dd7947](https://github.com/jdx/hk/commit/4dd7947f8e882dccf1c8d68dd928a10c18a255d3)
- added "hide" property by [@jdx](https://github.com/jdx) in [a98a2c4](https://github.com/jdx/hk/commit/a98a2c4ef98ccbd24413abaa3017d84905e22a8a)

### 🚜 Refactor

- LinterStep -> Step by [@jdx](https://github.com/jdx) in [#80](https://github.com/jdx/hk/pull/80)
- move hook to hook.rs by [@jdx](https://github.com/jdx) in [#81](https://github.com/jdx/hk/pull/81)
- stash_method by [@jdx](https://github.com/jdx) in [1e92a9b](https://github.com/jdx/hk/commit/1e92a9b4120a15f3979410f717e452b0472b2711)
- hook_ctx by [@jdx](https://github.com/jdx) in [56936d9](https://github.com/jdx/hk/commit/56936d97331b64ccf6a8168e2a028fefba94a9aa)
- use CancellationToken by [@jdx](https://github.com/jdx) in [64a8866](https://github.com/jdx/hk/commit/64a8866b314e45b821592b111cd85b33a5793542)
- build_step_jobs by [@jdx](https://github.com/jdx) in [0b1aafe](https://github.com/jdx/hk/commit/0b1aafe0ddbd22b151305956467469acbea73922)
- file listing by [@jdx](https://github.com/jdx) in [486d0dd](https://github.com/jdx/hk/commit/486d0dd210a85ad8260bb6ccf969d60a48bab22f)
- file adding by [@jdx](https://github.com/jdx) in [ffa9be7](https://github.com/jdx/hk/commit/ffa9be71c829a98932cfb0584e3e3b6a39e0bac3)

### 📚 Documentation

- add pkl intro by [@jdx](https://github.com/jdx) in [fb3eccc](https://github.com/jdx/hk/commit/fb3eccc474d5f7f087c412ad781f3a800fb3d91a)

### ⚡ Performance

- fetch unstaged/staged file lists in parallel by [@jdx](https://github.com/jdx) in [0f6fa56](https://github.com/jdx/hk/commit/0f6fa56031f797a1881a97898e70c3b9f4755091)

### 🧪 Testing

- ensure depends works by [@jdx](https://github.com/jdx) in [68c725d](https://github.com/jdx/hk/commit/68c725dc2886386ce5b18024d19463514e73f417)

### 🔍 Other Changes

- Include `.tfvars` files in Terraform builtin by [@thomasleese](https://github.com/thomasleese) in [#75](https://github.com/jdx/hk/pull/75)
- use ubuntu-latest in GHA by [@jdx](https://github.com/jdx) in [7fea380](https://github.com/jdx/hk/commit/7fea380ea585f02d4051cacca063f933ba849e93)

### New Contributors

- @thomasleese made their first contribution in [#75](https://github.com/jdx/hk/pull/75)

## [0.7.5](https://github.com/jdx/hk/compare/v0.7.4..v0.7.5) - 2025-04-11

### 🐛 Bug Fixes

- bugs by [@jdx](https://github.com/jdx) in [6b9fc78](https://github.com/jdx/hk/commit/6b9fc78ed033d7a6874f1e0c801af049c0ac9b4d)
- apply patch on ctrl-c by [@jdx](https://github.com/jdx) in [4bad9a0](https://github.com/jdx/hk/commit/4bad9a0cb147f660e62abad26020065d987d4e9f)

## [0.7.4](https://github.com/jdx/hk/compare/v0.7.3..v0.7.4) - 2025-04-11

### 🐛 Bug Fixes

- many fixes by [@jdx](https://github.com/jdx) in [7503e09](https://github.com/jdx/hk/commit/7503e09cda70d5916ac82ebf70b10a2388dc09e6)

### 🔍 Other Changes

- update deps by [@jdx](https://github.com/jdx) in [e1bce6d](https://github.com/jdx/hk/commit/e1bce6d7adbbdc062a99472cbe15222a3eb192fb)

## [0.7.3](https://github.com/jdx/hk/compare/v0.7.2..v0.7.3) - 2025-04-10

### 🐛 Bug Fixes

- added env var for HK_STASH by [@jdx](https://github.com/jdx) in [417e683](https://github.com/jdx/hk/commit/417e68300803492dcb8015239ace7bad1a04fb01)

## [0.7.2](https://github.com/jdx/hk/compare/v0.7.1..v0.7.2) - 2025-04-10

### 🐛 Bug Fixes

- bug when depends not running by [@jdx](https://github.com/jdx) in [249cda3](https://github.com/jdx/hk/commit/249cda3718349ca7f49dc9a4f64fae6c847df9de)
- bugs by [@jdx](https://github.com/jdx) in [c6f8f5a](https://github.com/jdx/hk/commit/c6f8f5a66cf0b36b73d732b994eeb90d378f3f03)
- many things by [@jdx](https://github.com/jdx) in [df4c426](https://github.com/jdx/hk/commit/df4c42605d0e0f2526573ad8b307ab938179bc9c)

### 🔍 Other Changes

- Update go_fmt.pkl by [@jdx](https://github.com/jdx) in [b376ffc](https://github.com/jdx/hk/commit/b376ffc308a7345b99447d0bf7fa85c24c858a96)
- Update shfmt.pkl by [@jdx](https://github.com/jdx) in [a45b08c](https://github.com/jdx/hk/commit/a45b08cbcbdd7d06b2239c6b780475ef32b2c4e4)
- Update terraform.pkl by [@jdx](https://github.com/jdx) in [8357957](https://github.com/jdx/hk/commit/835795774dd3dd7871f495bb6c069cfea31b1619)

## [0.7.1](https://github.com/jdx/hk/compare/v0.7.0..v0.7.1) - 2025-04-09

### 🚀 Features

- interactive option by [@jdx](https://github.com/jdx) in [63dd3fd](https://github.com/jdx/hk/commit/63dd3fd733f7b7f7fffe085601acaa54e94e151e)
- exclude by [@jdx](https://github.com/jdx) in [6e68927](https://github.com/jdx/hk/commit/6e689271fcd7655de04c5532ce4a1fbb586453c1)
- allow disabling libgit2 by [@jdx](https://github.com/jdx) in [#67](https://github.com/jdx/hk/pull/67)

### 📚 Documentation

- clarify LinterStep by [@jdx](https://github.com/jdx) in [58ad9e9](https://github.com/jdx/hk/commit/58ad9e9f660aa8da6fb7a8b4265d1c3b73e9fc64)

### 🔍 Other Changes

- updated deps by [@jdx](https://github.com/jdx) in [5b8f1a3](https://github.com/jdx/hk/commit/5b8f1a3cbd2bdcc9caef1844f5af636ec6f6f631)

## [0.7.0](https://github.com/jdx/hk/compare/v0.6.5..v0.7.0) - 2025-04-04

### 🚀 Features

- new pkl structure by [@jdx](https://github.com/jdx) in [#56](https://github.com/jdx/hk/pull/56)

## [0.6.5](https://github.com/jdx/hk/compare/v0.6.4..v0.6.5) - 2025-03-30

### 🚀 Features

- show pending groups by [@jdx](https://github.com/jdx) in [497fa7e](https://github.com/jdx/hk/commit/497fa7e3af17805e645533a44b51786ea35df6ab)
- progress bar by [@jdx](https://github.com/jdx) in [4e91410](https://github.com/jdx/hk/commit/4e914109f11cdaf8a7f4bf69c146dc2b13afcba6)
- show progress of git actions by [@jdx](https://github.com/jdx) in [01f66dc](https://github.com/jdx/hk/commit/01f66dcf47c2e375d665dc312a589d11df783ece)
- show progress of git stashing by [@jdx](https://github.com/jdx) in [56f1353](https://github.com/jdx/hk/commit/56f135303bb14848397065b2980feaa141b4e72c)

### 🐛 Bug Fixes

- tests by [@jdx](https://github.com/jdx) in [3f97453](https://github.com/jdx/hk/commit/3f97453a4c6e9b8c2cbc8c912803295973293e7f)
- truncation by [@jdx](https://github.com/jdx) in [57c49c2](https://github.com/jdx/hk/commit/57c49c209a6e3f355de2c8b4e400f5fc1917cab6)
- use repo root as cwd by [@jdx](https://github.com/jdx) in [0e7b1a7](https://github.com/jdx/hk/commit/0e7b1a721d14d57bbd9255f6e74f1fef0c9257d0)
- correct generated hk.pkl by [@jdx](https://github.com/jdx) in [1dd67e4](https://github.com/jdx/hk/commit/1dd67e4f18a771b0d4250571960cfc06189685e4)
- set errexit by [@jdx](https://github.com/jdx) in [3c45fb7](https://github.com/jdx/hk/commit/3c45fb77e0bf42b3e25a402fe4504042c1cc669b)
- set errexit by [@jdx](https://github.com/jdx) in [b7635c3](https://github.com/jdx/hk/commit/b7635c314ceda4a1bb3fe1d66cf5121a2d8864f1)
- set errexit by [@jdx](https://github.com/jdx) in [eaf7dd0](https://github.com/jdx/hk/commit/eaf7dd0d2dc6cf83f21b8efe528b8fa5563667e7)
- remove test code from actionlint by [@jdx](https://github.com/jdx) in [db07406](https://github.com/jdx/hk/commit/db074062e47d0446605256c73b7d9ceeed689931)

### 🧪 Testing

- tweak by [@jdx](https://github.com/jdx) in [035adca](https://github.com/jdx/hk/commit/035adca93646c2e5a0c4fd09f627cbf05debb6f1)

### 🔍 Other Changes

- bump deps by [@jdx](https://github.com/jdx) in [625df04](https://github.com/jdx/hk/commit/625df04ca2b2c7b95555200ba4ff7384640a3523)
- bump deps by [@jdx](https://github.com/jdx) in [4d257f9](https://github.com/jdx/hk/commit/4d257f96e7a8d8c4f87be0591e505db646d555e7)

## [0.6.4](https://github.com/jdx/hk/compare/v0.6.3..v0.6.4) - 2025-03-29

### 🐛 Bug Fixes

- clean up output when empty by [@jdx](https://github.com/jdx) in [0e01b92](https://github.com/jdx/hk/commit/0e01b92aa668f391a0b3256e0d7635c4b2b6e26e)
- more output tweaks by [@jdx](https://github.com/jdx) in [6bfaae8](https://github.com/jdx/hk/commit/6bfaae830dc59e93b392f3d6141f9f5dc277601b)
- show output file on error by [@jdx](https://github.com/jdx) in [c413a03](https://github.com/jdx/hk/commit/c413a03d1e9b5c45c2fd0d7f6c5e47a2ad847bb6)

### 🔍 Other Changes

- wip by [@jdx](https://github.com/jdx) in [f2cd324](https://github.com/jdx/hk/commit/f2cd32465e473f13f1c54e567efd4f3b6a730fed)

## [0.6.3](https://github.com/jdx/hk/compare/v0.6.2..v0.6.3) - 2025-03-29

### 🚀 Features

- clx v2 by [@jdx](https://github.com/jdx) in [#45](https://github.com/jdx/hk/pull/45)

## [0.6.2](https://github.com/jdx/hk/compare/v0.6.1..v0.6.2) - 2025-03-24

### 🚀 Features

- allow specifying any git hooks by [@jdx](https://github.com/jdx) in [#42](https://github.com/jdx/hk/pull/42)

### 🐛 Bug Fixes

- glob after dir by [@jdx](https://github.com/jdx) in [dd26b0a](https://github.com/jdx/hk/commit/dd26b0a497c357a61da997ea131bf25a6d18f97a)

### 🚜 Refactor

- move failed mutex to ctx by [@jdx](https://github.com/jdx) in [1d9074b](https://github.com/jdx/hk/commit/1d9074b9a3d0ffcb21c7b0c6e94b40ff9c4d533b)
- move tctx into ctx by [@jdx](https://github.com/jdx) in [d7b6bbd](https://github.com/jdx/hk/commit/d7b6bbd6fa8008d05a5199a0ebd8d074cb9b843c)
- move semaphore to ctx by [@jdx](https://github.com/jdx) in [1399920](https://github.com/jdx/hk/commit/1399920df0b9fe38cdaaf25550c6c28008a89188)
- remove lint by [@jdx](https://github.com/jdx) in [331507c](https://github.com/jdx/hk/commit/331507c055b9575aa71ba28ea67f4072d57730f5)
- move step to ctx by [@jdx](https://github.com/jdx) in [3300747](https://github.com/jdx/hk/commit/3300747f984a656c39f6e1fa585cc3a02ec3c2c4)
- remove files_in_contention from run_step by [@jdx](https://github.com/jdx) in [9ce5c44](https://github.com/jdx/hk/commit/9ce5c44f5be8759bfeb0a4c7dba3edce0751ab30)
- break step classes into separate files by [@jdx](https://github.com/jdx) in [f47b38d](https://github.com/jdx/hk/commit/f47b38d56ddc6f77989ef3f28356051af1419cef)
- remove unnecessary file_locks mutex by [@jdx](https://github.com/jdx) in [c7bf181](https://github.com/jdx/hk/commit/c7bf1810739599ea5ee696c72321cbc33c45a7a6)
- added queue by [@jdx](https://github.com/jdx) in [#41](https://github.com/jdx/hk/pull/41)

## [0.6.1](https://github.com/jdx/hk/compare/v0.6.0..v0.6.1) - 2025-03-22

### 🚀 Features

- commit-msg hook by [@jdx](https://github.com/jdx) in [aa55aee](https://github.com/jdx/hk/commit/aa55aeec29e0c71db8ff49d9cebd55872d76d32a)

### 🐛 Bug Fixes

- make files relative to dir instead of repo root by [@jdx](https://github.com/jdx) in [8626a46](https://github.com/jdx/hk/commit/8626a468d1bd08a6a4bb467fb6142d701ad2f116)

## [0.6.0](https://github.com/jdx/hk/compare/v0.5.1..v0.6.0) - 2025-03-21

### 🚀 Features

- prepare-commit-msg by [@jdx](https://github.com/jdx) in [#37](https://github.com/jdx/hk/pull/37)

### 🔍 Other Changes

- added mise deps by [@jdx](https://github.com/jdx) in [d73a13c](https://github.com/jdx/hk/commit/d73a13c6bfc9de2a4180523351ca19a67fceb01a)

## [0.5.1](https://github.com/jdx/hk/compare/v0.5.0..v0.5.1) - 2025-03-20

### 🚀 Features

- added --force flag to generate by [@jdx](https://github.com/jdx) in [09b63ff](https://github.com/jdx/hk/commit/09b63ff1a220cfbc804624270c31fa60155dc102)

### 🐛 Bug Fixes

- disable check_first for cargo-check/clippy by [@jdx](https://github.com/jdx) in [5546426](https://github.com/jdx/hk/commit/5546426fc3809ab6a11c2e7280eed5e585fb8ac3)
- make pre-push hook function correctly by [@jdx](https://github.com/jdx) in [#35](https://github.com/jdx/hk/pull/35)

### 🔍 Other Changes

- Update about.md by [@jdx](https://github.com/jdx) in [aba3525](https://github.com/jdx/hk/commit/aba3525bc9eb27260ed19c377091de35a5c5b90a)
- Update about.md by [@jdx](https://github.com/jdx) in [c320d35](https://github.com/jdx/hk/commit/c320d35065fea507fdfd8d1d835e230c4430d18d)
- Update about.md by [@jdx](https://github.com/jdx) in [84a3d96](https://github.com/jdx/hk/commit/84a3d96a90aa730ca9147ede22947645a1d9a229)
- remove `rustup up` by [@jdx](https://github.com/jdx) in [#36](https://github.com/jdx/hk/pull/36)
- added `mise run release` task by [@jdx](https://github.com/jdx) in [ea39789](https://github.com/jdx/hk/commit/ea39789c6604f74bd9cb0963911bf3537ea6c419)

## [0.5.0](https://github.com/jdx/hk/compare/v0.4.6..v0.5.0) - 2025-02-25

### 🚀 Features

- --from-ref/--to-ref by [@jdx](https://github.com/jdx) in [de47fa4](https://github.com/jdx/hk/commit/de47fa4d107d4edb580d7e6cbc744999f29bd06e)

### 📚 Documentation

- data-loss bug has been resolved by [@jdx](https://github.com/jdx) in [bc4390e](https://github.com/jdx/hk/commit/bc4390ea4f75215f65ed57ffbd78dd0e25f203dd)
- update all docs by [@jdx](https://github.com/jdx) in [d42f97b](https://github.com/jdx/hk/commit/d42f97b2e87dc0efeb58d99d5bbb1c0295c48e16)

### 🔍 Other Changes

- Update README.md by [@jdx](https://github.com/jdx) in [a56321d](https://github.com/jdx/hk/commit/a56321d68ae945cf7bd1ec6f801d25dce21c8867)

## [0.4.6](https://github.com/jdx/hk/compare/v0.4.5..v0.4.6) - 2025-02-24

### 🚀 Features

- batch by [@jdx](https://github.com/jdx) in [9f0e3f6](https://github.com/jdx/hk/commit/9f0e3f6c8277c73e58f4f3ea621a75bae0e2f522)

## [0.4.5](https://github.com/jdx/hk/compare/v0.4.4..v0.4.5) - 2025-02-23

### 🚀 Features

- added env field to step/linter by [@jdx](https://github.com/jdx) in [ee02aa0](https://github.com/jdx/hk/commit/ee02aa0475df486a9d0188cbc84198209f038f40)
- filter check_first with list of files by [@jdx](https://github.com/jdx) in [d97ac4f](https://github.com/jdx/hk/commit/d97ac4fd9fba1f5c21b0d1e245095fa3ae263b7f)

### 🐛 Bug Fixes

- use `--force` when popping unstaged changes by [@jdx](https://github.com/jdx) in [bed8692](https://github.com/jdx/hk/commit/bed8692a005e23f117139dfb2eccf73ddef0b460)
- workspace_indicator with cargo-fmt by [@jdx](https://github.com/jdx) in [6832fd3](https://github.com/jdx/hk/commit/6832fd3f98055378e4b0b7169eb4aa0b0700cd5b)
- show warning if missing fix files by [@jdx](https://github.com/jdx) in [62051eb](https://github.com/jdx/hk/commit/62051ebab721d9f040f4fcb26a3dd38f09071f1a)

### 🔍 Other Changes

- cargo up by [@jdx](https://github.com/jdx) in [d1fd40b](https://github.com/jdx/hk/commit/d1fd40b8d5cd4f765ce16f8104d24e9d5dbd9a77)

## [0.4.4](https://github.com/jdx/hk/compare/v0.4.3..v0.4.4) - 2025-02-22

### 🚀 Features

- support eslint by [@jdx](https://github.com/jdx) in [34ec22d](https://github.com/jdx/hk/commit/34ec22dd7f9193e55a6025ad69cbd7b2b5afbadf)

### 🐛 Bug Fixes

- use List instead of Listing by [@jdx](https://github.com/jdx) in [48edd5d](https://github.com/jdx/hk/commit/48edd5d77021d280b29b11995509a278a7d0ec7b)

### 📚 Documentation

- update example by [@jdx](https://github.com/jdx) in [84cb727](https://github.com/jdx/hk/commit/84cb7277d9e2da1895b65f271320f0d7566a0a7f)
- update benchmark.png by [@jdx](https://github.com/jdx) in [8fbfbec](https://github.com/jdx/hk/commit/8fbfbec1d6131b071aea7f836e00e31006e63037)

### 🧪 Testing

- fix check_first test by [@jdx](https://github.com/jdx) in [92c25c6](https://github.com/jdx/hk/commit/92c25c603c446cd0c1be6a3fef7aa83641cdfc37)

### 🔍 Other Changes

- rustfmt by [@jdx](https://github.com/jdx) in [4aa7bfb](https://github.com/jdx/hk/commit/4aa7bfb2f0b5408cdc981f952587f48da16a76e8)
- build cli for benchmark by [@jdx](https://github.com/jdx) in [cd4c016](https://github.com/jdx/hk/commit/cd4c0163b51744347a38f09d90d02f142063a05c)
- macos code signing by [@jdx](https://github.com/jdx) in [782b290](https://github.com/jdx/hk/commit/782b2900e712cf82eed347b672e9a9e09117b46f)

## [0.4.3](https://github.com/jdx/hk/compare/v0.4.2..v0.4.3) - 2025-02-21

### 🚀 Features

- cache config by [@jdx](https://github.com/jdx) in [6791c00](https://github.com/jdx/hk/commit/6791c00a7da09b0929ccb258f8b86ce7cd892602)
- check_diff and check_list_files added (but do nothing extra yet) by [@jdx](https://github.com/jdx) in [4aea0a8](https://github.com/jdx/hk/commit/4aea0a85d2c2b45da365a4ebff8676aa03a07719)
- stub out new pkl fields by [@jdx](https://github.com/jdx) in [5a598c3](https://github.com/jdx/hk/commit/5a598c3c69b9cffe2215454eb57b6d9b0209f313)
- workspace_indicator by [@jdx](https://github.com/jdx) in [#21](https://github.com/jdx/hk/pull/21)

### 🐛 Bug Fixes

- improve output a bit by [@jdx](https://github.com/jdx) in [9f4b534](https://github.com/jdx/hk/commit/9f4b5346d58ba695254f49215f3bd172fde0f72f)

### 📚 Documentation

- add more stuff to the example by [@jdx](https://github.com/jdx) in [614f47b](https://github.com/jdx/hk/commit/614f47b9d301257128eaf495e821bfe5f623cc24)
- add more stuff to the example by [@jdx](https://github.com/jdx) in [7ca1c36](https://github.com/jdx/hk/commit/7ca1c363c1bc2e0722216bc74d8111ba26d7e50b)

### 🧪 Testing

- fix tests by [@jdx](https://github.com/jdx) in [7eb11ca](https://github.com/jdx/hk/commit/7eb11ca0f3219efc28f641c720696ae25ae86d6a)

### 🔍 Other Changes

- fix release job by [@jdx](https://github.com/jdx) in [1604dbc](https://github.com/jdx/hk/commit/1604dbc801d4f2c9574eabdec5d7076f7f478841)
- update rust by [@jdx](https://github.com/jdx) in [630f9f7](https://github.com/jdx/hk/commit/630f9f72fc5ad6208c10da5a200eca93fcd2cbc6)
- update rust by [@jdx](https://github.com/jdx) in [0ad4c71](https://github.com/jdx/hk/commit/0ad4c714fae80e3729de2de2800d0740fd38d702)

## [0.4.2](https://github.com/jdx/hk/compare/v0.4.1..v0.4.2) - 2025-02-21

### 🐛 Bug Fixes

- use real stashing by [@jdx](https://github.com/jdx) in [#22](https://github.com/jdx/hk/pull/22)

### 🚜 Refactor

- paving the way for batching steps by [@jdx](https://github.com/jdx) in [f8c4ff3](https://github.com/jdx/hk/commit/f8c4ff368ebd9be348f5bc8aee4da8ab40c1f892)

### 📚 Documentation

- favicon by [@jdx](https://github.com/jdx) in [2fb8aa0](https://github.com/jdx/hk/commit/2fb8aa0b7db244b13c7ddb102baba08b22b9fa97)

### 🔍 Other Changes

- fix draft release by [@jdx](https://github.com/jdx) in [3d79627](https://github.com/jdx/hk/commit/3d796276daa63e62af74765f190d6078d965fc3f)
- Delete pkl/builtins/prettier_package_json.pkl by [@jdx](https://github.com/jdx) in [44dc0f0](https://github.com/jdx/hk/commit/44dc0f002fe3e1fa9fd4e6aa6b590fbdcb2d60cb)
- make compatible with lowest semver by [@jdx](https://github.com/jdx) in [444e6e2](https://github.com/jdx/hk/commit/444e6e2910ed85275e4b79c4fe6bf087bc446fdf)
- Update README.md by [@jdx](https://github.com/jdx) in [694cea7](https://github.com/jdx/hk/commit/694cea77aa990d806f0c60ad7bc33554f9e0b472)
- Update README.md by [@jdx](https://github.com/jdx) in [9e527f4](https://github.com/jdx/hk/commit/9e527f49d9d651f7b45d0c80800d536790fff02f)
- Update README.md by [@jdx](https://github.com/jdx) in [cc09b3d](https://github.com/jdx/hk/commit/cc09b3ddc30e8e958bfc071a9110eb07955216ad)
- Update getting_started.md by [@jdx](https://github.com/jdx) in [3a878d5](https://github.com/jdx/hk/commit/3a878d53d4165be85ca3e35157667bfc16223ba6)

## [0.4.1](https://github.com/jdx/hk/compare/v0.4.0..v0.4.1) - 2025-02-20

### 🐛 Bug Fixes

- check step by [@jdx](https://github.com/jdx) in [7935824](https://github.com/jdx/hk/commit/7935824c6875977510b41931680f51d0ca09803a)

### 🔍 Other Changes

- draft release by [@jdx](https://github.com/jdx) in [8437542](https://github.com/jdx/hk/commit/843754268115439d8c972f8b7e08536aee9d2d88)

## [0.4.0](https://github.com/jdx/hk/compare/v0.3.3..v0.4.0) - 2025-02-20

### 🚀 Features

- new schema by [@jdx](https://github.com/jdx) in [#15](https://github.com/jdx/hk/pull/15)

### 🔍 Other Changes

- Update README.md by [@jdx](https://github.com/jdx) in [8ac0c21](https://github.com/jdx/hk/commit/8ac0c2161ff3fb1ff9a27d7ec1a12d1b08422a69)

## [0.3.3](https://github.com/jdx/hk/compare/v0.3.2..v0.3.3) - 2025-02-19

### 🔍 Other Changes

- bump version on releases in docs by [@jdx](https://github.com/jdx) in [33a1e5a](https://github.com/jdx/hk/commit/33a1e5a8095ebbed55f7f1b57bbf219b11e0f0a3)
- bump version on releases in docs by [@jdx](https://github.com/jdx) in [ca0c739](https://github.com/jdx/hk/commit/ca0c739faa0530a31c17630a1bf0642536bfc1e1)
- bump version on releases in docs by [@jdx](https://github.com/jdx) in [2d99a45](https://github.com/jdx/hk/commit/2d99a450c7601ffb578c823ed12ee4422be169b2)

## [0.3.2](https://github.com/jdx/hk/compare/v0.3.1..v0.3.2) - 2025-02-19

### 🔍 Other Changes

- fix pkl packageZipUrl by [@jdx](https://github.com/jdx) in [42daa33](https://github.com/jdx/hk/commit/42daa33cbb07df402bf4e527e38b8dae5ed8dfa7)

## [0.3.1](https://github.com/jdx/hk/compare/v0.3.0..v0.3.1) - 2025-02-19

### 🔍 Other Changes

- fix pkl to work as module by [@jdx](https://github.com/jdx) in [5cc993c](https://github.com/jdx/hk/commit/5cc993ce259f2951bb40aaa06539e2ed26c86199)
- fix pkl to work as module by [@jdx](https://github.com/jdx) in [4a97788](https://github.com/jdx/hk/commit/4a977880cf250d3b0e530910a16df00da162485a)

## [0.3.0](https://github.com/jdx/hk/compare/v0.2.4..v0.3.0) - 2025-02-19

### 🐛 Bug Fixes

- check_first logic by [@jdx](https://github.com/jdx) in [#11](https://github.com/jdx/hk/pull/11)
- only add changed files by [@jdx](https://github.com/jdx) in [218e254](https://github.com/jdx/hk/commit/218e2541ff942f3e5c695cfba0675e932489cbee)
- skip adding if no files by [@jdx](https://github.com/jdx) in [1313311](https://github.com/jdx/hk/commit/13133117a2c9c75278aa70a43c71b102c8443b8f)

### 🔍 Other Changes

- fix windows lint issue by [@jdx](https://github.com/jdx) in [8c4dade](https://github.com/jdx/hk/commit/8c4dade0e4f208e4489a5bc1c334347c192608b3)
- build pkl only on releases by [@jdx](https://github.com/jdx) in [0924566](https://github.com/jdx/hk/commit/09245666b9021c952be319ea23a8747a535dd4aa)
- fix CI by [@jdx](https://github.com/jdx) in [c9fa55b](https://github.com/jdx/hk/commit/c9fa55b74a527fbadaee413688b75953faf16470)
- Create renovate.json by [@jdx](https://github.com/jdx) in [a5bfbe8](https://github.com/jdx/hk/commit/a5bfbe835a39eeafa230f28df52513fad67af774)
- Update README.md by [@jdx](https://github.com/jdx) in [64d8f27](https://github.com/jdx/hk/commit/64d8f276cccb9f6b499d4d45d64e39b84906887b)
- package pkl into project by [@jdx](https://github.com/jdx) in [44adb46](https://github.com/jdx/hk/commit/44adb46a7856d30900f3cbcbd34678827411078e)
- added PklProject.deps.json by [@jdx](https://github.com/jdx) in [b392f84](https://github.com/jdx/hk/commit/b392f84fc88165b81fe47ce153d0cf38262eb2bf)
- move min_hk_version to base pkl by [@jdx](https://github.com/jdx) in [ff35c94](https://github.com/jdx/hk/commit/ff35c94aaeda5a4a091d9ac44289e1b5ff605b9a)
- stop building pkl to v0 by [@jdx](https://github.com/jdx) in [a62c874](https://github.com/jdx/hk/commit/a62c8748562f78af2a33e5a59e56d764bc4a7056)
- prettier on commands.json by [@jdx](https://github.com/jdx) in [6591de2](https://github.com/jdx/hk/commit/6591de2e9fefc69279a28bdf878d7f4d231af0eb)
- prettier on commands.json by [@jdx](https://github.com/jdx) in [216c4d0](https://github.com/jdx/hk/commit/216c4d0673ca0916f6be5b6eb9f55bbd2f1f409d)

## [0.2.4](https://github.com/jdx/hk/compare/v0.2.3..v0.2.4) - 2025-02-18

### 🚀 Features

- added depends/check_first/stomp configs by [@jdx](https://github.com/jdx) in [73480d0](https://github.com/jdx/hk/commit/73480d02ae058121ba6cc34bc3bb85a1b997280a)
- make depends work by [@jdx](https://github.com/jdx) in [8ac584d](https://github.com/jdx/hk/commit/8ac584d38a513c8b35dbd6bb66ff5c6224a1b2ab)

### 📚 Documentation

- improve by [@jdx](https://github.com/jdx) in [58a8744](https://github.com/jdx/hk/commit/58a874416ac75dc80c14c0a7c12f2f293813a68b)
- syntax by [@jdx](https://github.com/jdx) in [2a5abea](https://github.com/jdx/hk/commit/2a5abea382161cbda21db344c8db73f4370fb5fc)
- describe cli more by [@jdx](https://github.com/jdx) in [5ec008c](https://github.com/jdx/hk/commit/5ec008ca703f788fba8f9d4187115880a58e2093)

### 🔍 Other Changes

- added local hk wrapper by [@jdx](https://github.com/jdx) in [bff8b53](https://github.com/jdx/hk/commit/bff8b53c15d0dde5d2a72258282a71e368df1705)

## [0.2.3](https://github.com/jdx/hk/compare/v0.2.2..v0.2.3) - 2025-02-17

### 🚀 Features

- added HK_FILE to use a different config filename by [@jdx](https://github.com/jdx) in [51f1326](https://github.com/jdx/hk/commit/51f1326494ec18abbba10e59dcf3e19f839936a8)

### 🐛 Bug Fixes

- show better error message if pkl is missing by [@jdx](https://github.com/jdx) in [4b71530](https://github.com/jdx/hk/commit/4b715305f7603cf57a7cc5eaa771f3fc91ad6b5c)

### 📚 Documentation

- stronger message about WIP by [@jdx](https://github.com/jdx) in [c650bfa](https://github.com/jdx/hk/commit/c650bfa0d9a6892b7b56726830d59c9b137fd7bb)
- hn note by [@jdx](https://github.com/jdx) in [6143924](https://github.com/jdx/hk/commit/61439240b99d1d79a950b23d57515b1d824d2a2c)
- hn note by [@jdx](https://github.com/jdx) in [7630bf1](https://github.com/jdx/hk/commit/7630bf1943f0c44ea3fbd11eafbbdc6fec895db4)
- benchmark in readme by [@jdx](https://github.com/jdx) in [f75d7de](https://github.com/jdx/hk/commit/f75d7de9f1350be824251da9c78c246e039f6915)

### 🔍 Other Changes

- fix changelog generation version by [@jdx](https://github.com/jdx) in [18bc316](https://github.com/jdx/hk/commit/18bc3164c5f2ca3c3abc9a42eae1d93d81e79a33)
- updated http url by [@jdx](https://github.com/jdx) in [875b25c](https://github.com/jdx/hk/commit/875b25c068492eed78829d9d1a9d0aa6b9dd9ca6)
- benchmark by [@jdx](https://github.com/jdx) in [#6](https://github.com/jdx/hk/pull/6)
- benchmark by [@jdx](https://github.com/jdx) in [#7](https://github.com/jdx/hk/pull/7)

## [0.2.2](https://github.com/jdx/hk/compare/v0.2.1..v0.2.2) - 2025-02-17

### 🚀 Features

- HK_SKIP_HOOKS by [@jdx](https://github.com/jdx) in [5a07907](https://github.com/jdx/hk/commit/5a079075b6c841269ed3c12821eee545a5911849)
- added a bunch of AI barf by [@jdx](https://github.com/jdx) in [bdac3cd](https://github.com/jdx/hk/commit/bdac3cdb7af01efbdd158e522c7692a563249cac)

## [0.2.1](https://github.com/jdx/hk/compare/v0.2.0..v0.2.1) - 2025-02-17

### 🚀 Features

- grouping steps by [@jdx](https://github.com/jdx) in [a0dda64](https://github.com/jdx/hk/commit/a0dda64c057a37bf66c64e2f0ff6613248786247)
- init alias by [@jdx](https://github.com/jdx) in [6cd7390](https://github.com/jdx/hk/commit/6cd7390d3106e1aac904c5c89a14faf11f798de5)

### 🐛 Bug Fixes

- --check logic by [@jdx](https://github.com/jdx) in [0a0f66c](https://github.com/jdx/hk/commit/0a0f66c1f1278222551bed72765a41b6cd7ac26b)
- --check logic by [@jdx](https://github.com/jdx) in [e204037](https://github.com/jdx/hk/commit/e204037c5cd73485e2809aceee7904d9186e6803)

### 📚 Documentation

- docs: by [@jdx](https://github.com/jdx) in [25af7d8](https://github.com/jdx/hk/commit/25af7d8cd9838fced725914f6061f8740d944094)
- added pkl syntax by [@jdx](https://github.com/jdx) in [a71f3ab](https://github.com/jdx/hk/commit/a71f3abb4b98427d03a3e2ee037d876e7ce9def1)

### 🔍 Other Changes

- do not prettify commands.json by [@jdx](https://github.com/jdx) in [a0d2d0e](https://github.com/jdx/hk/commit/a0d2d0e82897a72956f7dbd6f244eb3e290e52e2)
- added actionlint to CI by [@jdx](https://github.com/jdx) in [3f42d91](https://github.com/jdx/hk/commit/3f42d91c6fe6e79e296d5a2014368e7bb4e4b0e8)
- wip by [@jdx](https://github.com/jdx) in [7e3bf67](https://github.com/jdx/hk/commit/7e3bf67c748f0d956f63e3048ee8c7603acf42a6)
- goat counter by [@jdx](https://github.com/jdx) in [d47a456](https://github.com/jdx/hk/commit/d47a456ab8a2e549a61964e152116fe74d333952)
- GA by [@jdx](https://github.com/jdx) in [035b1d8](https://github.com/jdx/hk/commit/035b1d869fdaf59e1b313dde0e6b5c628f4d0583)
- created flocks by [@jdx](https://github.com/jdx) in [343ab06](https://github.com/jdx/hk/commit/343ab06baebb3d1b580d1281045edbcfb1f6a913)
- disabled beta toolchain on CI by [@jdx](https://github.com/jdx) in [41e2028](https://github.com/jdx/hk/commit/41e20288d5c1b8f06183b7622ef01f1f3d99ea29)

## [0.2.0](https://github.com/jdx/hk/compare/v0.1.9..v0.2.0) - 2025-02-17

### 🚀 Features

- **breaking** use check/check_all instead of run/run_all by [@jdx](https://github.com/jdx) in [5a6555c](https://github.com/jdx/hk/commit/5a6555ce015d19083b2fdb526875b7133583efd4)

### 🐛 Bug Fixes

- tidy up step output by [@jdx](https://github.com/jdx) in [4196721](https://github.com/jdx/hk/commit/4196721a7e7f59d61062a1b4747fcc730370fc2f)
- recurse directories to find hk.pkl by [@jdx](https://github.com/jdx) in [d53b8f5](https://github.com/jdx/hk/commit/d53b8f56a66dad20fd15ce3a019554e13369b165)
- only stage changes if globs are defined by [@jdx](https://github.com/jdx) in [61b3514](https://github.com/jdx/hk/commit/61b351440154c8f45dbc90b72d148d26ab2924c4)
- only warn if failed adding staged files by [@jdx](https://github.com/jdx) in [7a2f92e](https://github.com/jdx/hk/commit/7a2f92e7287c217b086a85fd1fe501ab3edfeaf1)

### 🔍 Other Changes

- init by [@jdx](https://github.com/jdx) in [0a4e57c](https://github.com/jdx/hk/commit/0a4e57cf0f597ae8495b5ad250c9afff5948ad29)
- remove unused black tool by [@jdx](https://github.com/jdx) in [844a0a4](https://github.com/jdx/hk/commit/844a0a424ee362e861528525c6800bdbc046dd28)
- Update configuration.md by [@jdx](https://github.com/jdx) in [64178c6](https://github.com/jdx/hk/commit/64178c6cfe0c4820f088867e651b21ebfac5c7b6)
- switch to rpkl upstream by [@jdx](https://github.com/jdx) in [3d7e219](https://github.com/jdx/hk/commit/3d7e219e7f8686e9c3ebe0ba64a2490a4ae235e7)

<!-- generated by git-cliff -->
