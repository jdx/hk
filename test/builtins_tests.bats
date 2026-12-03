#!/usr/bin/env bats

setup() {
    load 'test_helper/common_setup'
    _common_setup
}

teardown() {
    _common_teardown
}

# Cases tagged git-backend-independent run only `hk test`, which never opens the
# repository through hk's git backend, so HK_LIBGIT2 cannot change their result.
# test:bats:libgit2 filters them out and leaves them to test:bats:nolibgit2
# rather than paying for "builtins tests run", the slowest case, twice.

# bats test_tags=git-backend-independent
@test "builtins tests run" {
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl" as Builtins
hooks {
  ["check"] {
    // Versioned and strict variants are exercised separately below.
    steps = Builtins.all
  }
}
PKL

    # The Bats task preinstalls runtimes before parallel test execution starts.
    export JAVA_HOME="$(mise where java@21)"
    # .NET tools such as csharpier find the runtime through DOTNET_ROOT, and the
    # stub's lazy install needs `dotnet` on PATH. mise drops its installs
    # directory from PATH when it runs a tool stub, so use the real directory
    # behind `mise where`'s link (mise's dotnet-root), not the link itself.
    DOTNET_ROOT="$(cd -P "$(mise where dotnet@10)" && pwd)"
    if [ ! -x "$DOTNET_ROOT/dotnet" ]; then
        fail "no .NET SDK at '$DOTNET_ROOT'; run mise-tasks/test/bats/setup first"
    fi
    export DOTNET_ROOT
    # Prepend so stub-pinned tools take precedence over any ambient tools
    # preinstalled on the runner (e.g. ubuntu-latest ships a global tsc).
    PATH="$PROJECT_ROOT/test/builtin_tool_fake_bins:$PROJECT_ROOT/test/builtin_tool_stubs:$JAVA_HOME/bin:$DOTNET_ROOT:$PATH"
    run hk test
    assert_success
    _record_test_timings builtins-all
    # At least the newlines builtin has a test
    assert_output --partial "ok - newlines :: fix bad file"
}

# bats test_tags=git-backend-independent
@test "tested builtins with check_diff have a diff test" {
    # A "diff" test applies check_diff's patch without falling back to the
    # fixer, so it fails when check_diff prints anything but a patch that git
    # apply accepts. Fix tests run `fix` directly and pass either way.
    cat <<PKL > missing.pkl
import "$PKL_PATH/Builtins.pkl"
output {
  value = Builtins.all.toMap()
    .filter((_, step) -> step.check_diff != null && !step.tests.isEmpty
      && !step.tests.toMap().values.any((t) -> t.run == "diff"))
    .keys.toListing()
  renderer = new JsonRenderer {}
}
PKL
    run pkl eval missing.pkl
    assert_success
    assert_output "[]"
}

# bats test_tags=git-backend-independent
@test "gitleaks staged option tests run" {
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl" as Builtins
hooks {
  ["check"] {
    steps {
      ["gitleaks"] = (Builtins.gitleaks) {
        scan = "staged"
      }
    }
  }
}
PKL

    PATH="$PROJECT_ROOT/test/builtin_tool_stubs:$PATH"
    run hk test --step gitleaks
    assert_success
    assert_output --partial "ok - gitleaks :: check bad staged file"
}

# bats test_tags=git-backend-independent
@test "betterleaks staged option tests run" {
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl" as Builtins
hooks {
  ["check"] {
    steps {
      ["betterleaks"] = (Builtins.betterleaks) {
        scan = "staged"
      }
    }
  }
}
PKL

    PATH="$PROJECT_ROOT/test/builtin_tool_stubs:$PATH"
    run hk test --step betterleaks
    assert_success
    assert_output --partial "ok - betterleaks :: check bad staged file"
}

# bats test_tags=git-backend-independent
@test "secret scanners scan every commit in the ref range with scan = commits" {
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl" as Builtins
hooks {
  ["check"] {
    steps {
      ["gitleaks"] = (Builtins.gitleaks) { scan = "commits" }
      ["betterleaks"] = (Builtins.betterleaks) { scan = "commits" }
      ["trufflehog"] = (Builtins.trufflehog) { scan = "commits" }
      ["kingfisher"] = (Builtins.kingfisher) { scan = "commits" }
    }
  }
}
PKL

    PATH="$PROJECT_ROOT/test/builtin_tool_stubs:$PATH"
    run hk test
    assert_success
    for step in gitleaks betterleaks trufflehog kingfisher; do
        assert_output --partial "ok - $step :: commits: secret added then removed in range"
        assert_output --partial "ok - $step :: commits: no ref range fails"
    done
}

# bats test_tags=git-backend-independent
@test "editorconfig-checker builtin tests run with editorconfig-checker v4" {
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl" as Builtins
hooks {
  ["check"] {
    steps {
      ["editorconfig_checker"] = Builtins.editorconfig_checker
    }
  }
}
PKL

    PATH="$PROJECT_ROOT/test/builtin_tool_stubs:$PATH"
    run hk test --step editorconfig_checker
    assert_success
    assert_output --partial "ok - editorconfig_checker :: check bad file"
    assert_output --partial "ok - editorconfig_checker :: check good file"
}

# bats test_tags=git-backend-independent
@test "editorconfig-checker v3 builtin tests run with ec" {
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl" as Builtins
hooks {
  ["check"] {
    steps {
      ["editorconfig_checker_v3"] = (Builtins.editorconfig_checker) {
        version = "3"
      }
    }
  }
}
PKL

    PATH="$PROJECT_ROOT/test/builtin_tool_stubs:$PATH"
    run hk test --step editorconfig_checker_v3
    assert_success
    assert_output --partial "ok - editorconfig_checker_v3 :: check bad file"
    assert_output --partial "ok - editorconfig_checker_v3 :: check good file"
}

# bats test_tags=git-backend-independent
@test "pinact v3 builtin tests run with pinact v3" {
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl" as Builtins
hooks {
  ["check"] {
    steps {
      ["pinact_v3"] = (Builtins.pinact) {
        version = "3"
      }
    }
  }
}
PKL

    PATH="$PROJECT_ROOT/test/builtin_tool_stubs_v3:$PATH"
    run hk test --step pinact_v3
    assert_success
    assert_output --partial "ok - pinact_v3 :: fix bad file and mismatched version comment"
}

# bats test_tags=git-backend-independent
@test "knip strict option tests run" {
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl" as Builtins
hooks {
  ["check"] {
    steps {
      ["knip_strict"] = (Builtins.knip) {
        strict = true
      }
    }
  }
}
PKL

    PATH="$PROJECT_ROOT/test/builtin_tool_stubs:$(mise where node@latest)/bin:$PATH"
    run hk test --step knip_strict
    assert_success
    assert_output --partial "ok - knip_strict :: check bad file"
}

# bats test_tags=git-backend-independent
@test "kubeconform dirs option retargets the glob and its tests" {
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl" as Builtins
hooks {
  ["check"] {
    steps {
      ["kubeconform_apps"] = (Builtins.kubeconform) {
        dirs = List("apps")
      }
    }
  }
}
PKL

    PATH="$PROJECT_ROOT/test/builtin_tool_stubs:$PATH"
    run hk test --step kubeconform_apps
    assert_success
    assert_output --partial "ok - kubeconform_apps :: check manifest without kind"
    assert_output --partial "ok - kubeconform_apps :: check skips helm values and kustomization"
}

# bats test_tags=git-backend-independent
@test "kubeconform test_dir keeps the tests valid when glob is replaced" {
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl" as Builtins
hooks {
  ["check"] {
    steps {
      ["kubeconform_gitops"] = (Builtins.kubeconform) {
        glob = Regex(#"^gitops/apps/[^/]+/[^/]+\.yaml$"#)
        test_dir = "gitops/apps/demo/"
      }
    }
  }
}
PKL

    PATH="$PROJECT_ROOT/test/builtin_tool_stubs:$PATH"
    run hk test --step kubeconform_gitops
    assert_success
    assert_output --partial "ok - kubeconform_gitops :: check manifest without kind"
}

@test "rumdl fixes apply the check_diff patch instead of rerunning the tool" {
    # The fixers are replaced by commands that would leave a marker, so the
    # expected output can only come from applying check_diff's patch. The
    # file needs lines deleted, which rumdl 0.1.0 wrote corrupt hunks for.
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl" as Builtins
hooks {
  ["fix"] {
    fix = true
    steps {
      ["rumdl_format"] = (Builtins.rumdl_format) {
        fix { command = "for f in {{ files }}; do echo fixer-ran > \"\$f\"; done" }
      }
    }
  }
}
PKL
    printf '# Hello\n\n\n\nParagraph\n\n\nMore\n' > a.md

    PATH="$PROJECT_ROOT/test/builtin_tool_stubs:$PATH"
    run hk fix --all
    assert_success
    run cat a.md
    assert_output $'# Hello\n\nParagraph\n\nMore'
}

# bats test_tags=git-backend-independent
@test "kubeconform extra_excludes adds to the default excludes" {
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl" as Builtins
hooks {
  ["check"] {
    steps {
      ["kubeconform_extra"] = (Builtins.kubeconform) {
        extra_excludes = List("**/custom.yaml")
        tests {
          ["check skips extra and default excludes"] {
            run = "check"
            tmpdir = true
            write {
              ["k8s/resource.yaml"] = "# no resources here\n"
              ["k8s/custom.yaml"] = "key: value\n"
              ["k8s/values.yaml"] = "key: value\n"
              ["k8s/kustomization.yaml"] = "key: value\n"
            }
            expect { code = 0 }
          }
        }
      }
    }
  }
}
PKL

    PATH="$PROJECT_ROOT/test/builtin_tool_stubs:$PATH"
    run hk test --step kubeconform_extra
    assert_success
    assert_output --partial "ok - kubeconform_extra :: check skips extra and default excludes"
}

@test "oxfmt skips the lockfiles it rejects on stdin" {
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl" as Builtins
hooks {
  ["fix"] {
    fix = true
    steps {
      ["oxfmt"] = Builtins.oxfmt
    }
  }
}
PKL
    printf 'const x:number=42' > foo.ts
    printf "lockfileVersion: '9.0'\n" > pnpm-lock.yaml
    printf '{"lockfileVersion":3}\n' > package-lock.json
    git add -A
    git -c commit.gpgsign=false commit -qm init

    PATH="$PROJECT_ROOT/test/builtin_tool_stubs:$PATH"
    run hk fix --all
    assert_success
    refute_output --partial "oxfmt failed"
    assert_equal "$(cat foo.ts)" "const x: number = 42;"
}

@test "shell builtins select extensionless sh scripts but not fish" {
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl" as Builtins
hooks {
  ["check"] {
    steps {
      ["shellcheck"] = (Builtins.shellcheck) {
        check = "echo shellcheck {{ files }}"
      }
      ["shfmt"] = (Builtins.shfmt) {
        check = "echo shfmt {{ files }}"
      }
    }
  }
}
PKL

    cat <<'SCRIPT' > script
#!/bin/sh
echo shell
SCRIPT
    cat <<'SCRIPT' > fish-script
#!/usr/bin/env fish
echo fish
SCRIPT

    run hk check --all
    assert_success
    assert_output --partial "shellcheck script"
    assert_output --partial "shfmt script"
    refute_output --partial "fish-script"
}

@test "ruff builtins select extensionless python scripts" {
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl" as Builtins
hooks {
  ["check"] {
    steps {
      ["ruff"] = (Builtins.ruff) {
        check = "for f in {{ files }}; do echo ruff:\$f; done"
      }
      ["ruff_format"] = (Builtins.ruff_format) {
        check = "for f in {{ files }}; do echo ruff_format:\$f; done"
      }
    }
  }
}
PKL

    echo "print('python')" > test.py
    cat <<'SCRIPT' > script
#!/usr/bin/env python
print('python')
SCRIPT
    chmod +x script
    echo "console.log('javascript')" > test.js

    run hk check --all
    assert_success
    assert_output --partial "ruff:script"
    assert_output --partial "ruff:test.py"
    assert_output --partial "ruff_format:script"
    assert_output --partial "ruff_format:test.py"
    refute_output --partial "test.js"
}

@test "black check_list_files limits a contended fix to files black would change" {
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl" as Builtins
hooks {
  ["fix"] {
    fix = true
    steps {
      // check_first is opt-in; with a second fixer on the same files it makes
      // hk run check_list_files first.
      ["black"] = (Builtins.black) { check_first = true }
      ["other"] {
        glob = "**/*.py"
        check = "true"
        fix = "true"
      }
    }
  }
}
PKL
    mkdir "a b"
    printf 'x=1\n' > "a b/bad.py"
    printf 'y = 2\n' > good.py
    git add -A

    PATH="$PROJECT_ROOT/test/builtin_tool_stubs:$PATH"
    HK_LOG=debug run hk fix --all
    assert_success
    assert_output --partial "DEBUG $ black a b/bad.py"
    refute_output --partial "DEBUG $ black a b/bad.py good.py"
    assert_equal "$(cat "a b/bad.py")" "x = 1"

    # A file black cannot parse is passed on to the fixer, which reports it,
    # even when its name contains the ": " that separates black's message.
    printf 'def(\n' > "broken: file.py"
    printf 'z=3\n' > bad2.py
    git add -A
    run hk fix --all
    assert_failure
    assert_output --partial "error: cannot format broken: file.py"
    assert_equal "$(cat bad2.py)" "z = 3"
}

@test "black check_list_files paths are resolved in the step's dir" {
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl" as Builtins
hooks {
  ["fix"] {
    fix = true
    steps {
      ["black"] = (Builtins.black) { dir = "ui"; check_first = true }
      ["other"] {
        glob = "**/*.py"
        check = "true"
        fix = "true"
      }
    }
  }
}
PKL
    mkdir ui
    printf 'x=1\n' > ui/bad.py
    printf 'y = 2\n' > ui/good.py
    git add -A

    PATH="$PROJECT_ROOT/test/builtin_tool_stubs:$PATH"
    HK_LOG=debug run hk fix --all
    assert_success
    assert_output --partial "DEBUG $ black bad.py"
    refute_output --partial "DEBUG $ black bad.py good.py"
    assert_equal "$(cat ui/bad.py)" "x = 1"
}

@test "jq and yq fixes apply the check_diff patch instead of rerunning the tool" {
    # The fixers are replaced by commands that would leave a marker, so the
    # expected output can only come from applying check_diff's patch.
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl" as Builtins
hooks {
  ["fix"] {
    fix = true
    steps {
      ["jq"] = (Builtins.jq) {
        fix { command = "for f in {{ files }}; do echo fixer-ran > \"\$f\"; done" }
      }
      ["yq"] = (Builtins.yq) {
        fix { command = "for f in {{ files }}; do echo fixer-ran > \"\$f\"; done" }
      }
    }
  }
}
PKL
    printf '{"b": 1, "a": [1,2]}' > data.json
    printf 'foo:   bar\nlist: [1, 2]\n' > config.yaml

    PATH="$PROJECT_ROOT/test/builtin_tool_stubs:$PATH"
    run hk fix --all
    assert_success
    run cat data.json
    assert_output $'{\n  "a": [\n    1,\n    2\n  ],\n  "b": 1\n}'
    run cat config.yaml
    assert_output $'foo: bar\nlist:\n  - 1\n  - 2'
}

@test "jq and yq report files they cannot parse and still fix the rest" {
    # Diffing a file against a failed run's empty output would make a patch
    # that empties the file, and a patch for only the files that parsed would
    # let hk report success.
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl" as Builtins
hooks {
  ["fix"] {
    fix = true
    steps {
      ["jq"] = Builtins.jq
      ["yq"] = Builtins.yq
    }
  }
}
PKL
    printf '{\n  // JSONC comment\n  "a": 1\n}\n' > tsconfig.json
    printf '{"b": 1, "a": 2}' > data.json
    printf 'a: [\n' > broken.yaml
    printf 'foo:   bar\n' > config.yaml
    chmod 755 data.json
    printf '{\n  "ok": true\n}\n' > formatted.json
    ln formatted.json formatted-link.json

    PATH="$PROJECT_ROOT/test/builtin_tool_stubs:$PATH"
    run hk fix --all --no-fail-fast
    assert_failure
    assert_output --partial "jq: parse error"
    assert_output --partial "bad file 'broken.yaml'"
    run cat tsconfig.json
    assert_output $'{\n  // JSONC comment\n  "a": 1\n}'
    run cat broken.yaml
    assert_output 'a: ['
    run cat data.json
    assert_output $'{\n  "a": 2,\n  "b": 1\n}'
    run cat config.yaml
    assert_output 'foo: bar'
    # The fixer keeps the file's permissions, leaves already formatted files
    # (and their links) alone, and leaves no temp files.
    [ -x data.json ]
    [ formatted.json -ef formatted-link.json ]
    assert_equal "$(find . -name '*.json.*' -o -name '*.yaml.*' | wc -l | tr -d ' ')" 0
}

@test "jq and yq check a batch of files without running the tool for each file" {
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl" as Builtins
hooks {
  ["check"] {
    steps {
      ["jq"] = Builtins.jq
      ["yq"] = Builtins.yq
    }
  }
}
PKL
    for i in $(seq 1 20); do
        printf '{\n  "a": %d\n}\n' "$i" > "data$i.json"
        printf 'a: %d\n' "$i" > "config$i.yaml"
    done
    printf '{"b": 1}' > unformatted.json
    printf 'b:  1\n' > unformatted.yaml
    # Formatted, but the batch run cannot tell, so these run on their own too.
    printf '1\n2\n' > several.json
    printf -- '---\nc: 1\n' > separator.yaml

    # Log each run's arguments to a file of its own, since batches run at the
    # same time, then run the tool. The tool may be a mise shim, which runs the
    # next one of that name on PATH, so the wrapper takes itself off PATH
    # first; otherwise the two run each other forever. The wrapper reads its
    # paths from the environment, so no quoting can break it.
    PATH="$PROJECT_ROOT/test/builtin_tool_stubs:$PATH"
    export SHIM_PATH=$PATH SHIM_LOGS=$TEST_TEMP_DIR
    mkdir "$TEST_TEMP_DIR/bin"
    cat > "$TEST_TEMP_DIR/bin/jq" <<'SHIM'
#!/bin/sh
tool=${0##*/}
printf '%s\n' "$*" > "$(mktemp "$SHIM_LOGS/$tool.log/XXXXXX")"
PATH=$SHIM_PATH
exec "$tool" "$@"
SHIM
    chmod +x "$TEST_TEMP_DIR/bin/jq"
    cp "$TEST_TEMP_DIR/bin/jq" "$TEST_TEMP_DIR/bin/yq"
    mkdir "$TEST_TEMP_DIR/jq.log" "$TEST_TEMP_DIR/yq.log"
    # Counts the runs of a tool, or those whose arguments are exactly $2.
    runs() {
        if [ $# -eq 1 ]; then
            find "$TEST_TEMP_DIR/$1.log" -type f | wc -l | tr -d ' '
        else
            grep -lxF -- "$2" "$TEST_TEMP_DIR/$1.log"/* | wc -l | tr -d ' '
        fi
    }
    PATH="$TEST_TEMP_DIR/bin:$PATH"

    # The two batched steps share the jobs, so 4 jobs give each step two
    # batches.
    HK_JOBS=4 run hk check --all --no-fail-fast
    assert_failure
    assert_output --partial "+++ b/unformatted.json"
    assert_output --partial "+++ b/unformatted.yaml"
    refute_output --partial "+++ b/data"
    refute_output --partial "+++ b/config"
    refute_output --partial "+++ b/several.json"
    refute_output --partial "+++ b/separator.yaml"
    # Each step's files make two batches. jq formats a batch in one run and
    # compares the output with the files in another, and yq formats a batch in
    # one run. Only the unformatted files and the two the batch run cannot
    # vouch for run on their own.
    assert_equal "$(runs jq)" 6
    assert_equal "$(runs yq)" 4
    assert_equal "$(runs jq '-S . several.json')" 1
    assert_equal "$(runs jq '-S . unformatted.json')" 1
    assert_equal "$(runs yq '-P separator.yaml')" 1
    assert_equal "$(runs yq '-P unformatted.yaml')" 1
}

# bats test_tags=git-backend-independent
@test "pkl keeps the readers of a parent PklProject" {
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl" as Builtins
hooks {
  ["check"] {
    steps {
      ["pkl"] = (Builtins.pkl) { dir = "sub" }
    }
  }
}
PKL
    cat <<PKL > PklProject
amends "pkl:Project"
evaluatorSettings { externalModuleReaders { ["other"] { executable = "missing-reader" } } }
PKL
    mkdir sub
    echo 'x = import("other:/x.pkl")' > sub/a.pkl
    git add .

    run hk check --all
    assert_failure
    assert_output --partial "missing-reader"
}
