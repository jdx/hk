setup() {
    load 'test_helper/common_setup'
    _common_setup
}
teardown() {
    _common_teardown
}

@test "conventional commit builtin validates configured scopes" {
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl"
hooks {
  ["commit-msg"] {
    steps {
      ["conventional-commit"] = (Builtins.check_conventional_commit) {
        allowed_scopes = List("web", "api")
      }
    }
  }
}
PKL

    for title in "fix(api): fix auth" "feat(web): add dashboard" "fix(api)!: change auth" "fix: fix auth"; do
        printf '%s\n' "$title" > "commit message.txt"
        run hk run commit-msg "commit message.txt"
        assert_success
    done

    printf '%s\n' "fix(other): fix auth" > "commit message.txt"
    run hk run commit-msg "commit message.txt"
    assert_failure
    assert_output --partial "Invalid commit scope: 'other'. Allowed scopes: web, api"
}

@test "conventional commit builtin rejects comma-containing scope entries" {
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl"
hooks {
  ["commit-msg"] {
    steps {
      ["conventional-commit"] = (Builtins.check_conventional_commit) {
        allowed_scopes = List("web,api")
      }
    }
  }
}
PKL

    run hk validate
    assert_failure
    assert_output --partial "allowed_scopes entries must not contain commas"
}

@test "conventional commit builtin with empty scopes allows only unscoped commits" {
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl"
hooks {
  ["commit-msg"] {
    steps {
      ["conventional-commit"] = (Builtins.check_conventional_commit) {
        allowed_scopes = List()
      }
    }
  }
}
PKL

    printf '%s\n' "fix: fix auth" > message.txt
    run hk run commit-msg message.txt
    assert_success

    printf '%s\n' "fix(api): fix auth" > message.txt
    run hk run commit-msg message.txt
    assert_failure
    assert_output --partial "Invalid commit scope: 'api'"
}

@test "commit-msg hook" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks = new {
    ["commit-msg"] {
        steps {
            ["validate-commit-msg"] {
                check = "grep -q '^feat: ' {{commit_msg_file}} || (echo 'Commit message must start with feat:' >&2 && exit 1)"
            }
        }
    }
}
EOF
    hk install
    echo "test" > test.txt
    git add test.txt
    run git commit -m "test"
    assert_failure
    assert_output --partial "Commit message must start with feat:"

    run git commit -m "feat: add test file"
    assert_success
}

@test "commit-msg hook in worktree" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks = new {
    ["commit-msg"] {
        steps {
            ["validate-commit-msg"] {
                check = "grep -q '^feat: ' {{commit_msg_file}} || (echo 'Commit message must start with feat:' >&2 && exit 1)"
            }
        }
    }
}
EOF
    # Need an initial commit before creating a worktree
    echo "init" > init.txt
    git add init.txt
    git commit -m "feat: initial commit"

    hk install

    # Create a worktree
    git worktree add ../worktree -b test-branch
    cp hk.pkl ../worktree/hk.pkl
    cd ../worktree

    echo "test" > test.txt
    git add test.txt
    run git commit -m "test"
    assert_failure
    assert_output --partial "Commit message must start with feat:"

    run git commit -m "feat: add test file"
    assert_success
}

@test "conventional commit builtin checks header length and blank line before body" {
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl"
hooks {
  ["commit-msg"] {
    steps {
      ["conventional-commit"] = (Builtins.check_conventional_commit) {
        max_header_length = 20
      }
    }
  }
}
PKL

    printf 'fix: short title\n\nbody\n' > message.txt
    run hk run commit-msg message.txt
    assert_success

    printf 'Reapply "fix: a very long original title"\n' > message.txt
    run hk run commit-msg message.txt
    assert_success

    printf 'fix: this title is far too long\n' > message.txt
    run hk run commit-msg message.txt
    assert_failure
    assert_output --partial "Header is too long"

    printf 'fix: title\ncontext\n' > message.txt
    run hk run commit-msg message.txt
    assert_failure
    assert_output --partial "one blank line after the description"
}

@test "conventional commit builtin ignores the configured git comment character" {
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl"
hooks {
  ["commit-msg"] {
    steps {
      ["conventional-commit"] = Builtins.check_conventional_commit
    }
  }
}
PKL
    git config core.commentChar ';'

    printf 'fix: title\n; Please enter the commit message\n' > message.txt
    run hk run commit-msg message.txt
    assert_success
}

@test "conventional commit builtin uses the last of core.commentString and core.commentChar" {
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl"
hooks {
  ["commit-msg"] {
    steps {
      ["conventional-commit"] = Builtins.check_conventional_commit
    }
  }
}
PKL
    git config core.commentString ';'
    git config --add core.commentChar '%'

    printf 'fix: title\n%% Please enter the commit message\n' > message.txt
    run hk run commit-msg message.txt
    assert_success

    printf 'fix: title\n; not a comment\n' > message.txt
    run hk run commit-msg message.txt
    assert_failure
}

@test "commit-msg runs for each commit in a ref range" {
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl"
hooks {
  ["commit-msg"] {
    steps {
      ["conventional-commit"] = Builtins.check_conventional_commit
    }
  }
}
PKL
    git add hk.pkl
    git commit -q -m "chore: add hk config"
    base=$(git rev-parse HEAD)
    for title in "feat: first" "fix: second"; do
        git commit -q --allow-empty --no-verify -m "$title"
    done

    run hk run commit-msg --from-ref "$base" --to-ref HEAD
    assert_success

    git commit -q --allow-empty --no-verify -m "bad message"
    git commit -q --allow-empty --no-verify -m "fix: fourth"
    run hk run commit-msg --from-ref "$base"
    assert_failure
    assert_output --partial "(3 of 4 in"
    assert_output --partial "failed the commit-msg hook"

    run hk run commit-msg --from-ref "$base" --sarif out.sarif
    assert_failure
    assert_output --partial "not supported"

    run hk run commit-msg --from-ref ""
    assert_failure
    assert_output --partial "must not be empty"

    run hk run commit-msg --from-ref HEAD --json
    assert_failure
    assert_output --partial "--json requires --plan or --why"

    run hk run commit-msg --from-ref "$base" --plan --json
    assert_failure
    assert_output --partial "not supported"

    git config i18n.logOutputEncoding ISO-8859-1
    git commit -q --allow-empty --no-verify -m "feat: café"
    run hk run commit-msg --from-ref HEAD~1
    assert_success
    git config --unset i18n.logOutputEncoding

    run hk run commit-msg --pr
    assert_success
    assert_output --partial "no commits in main..HEAD"

    run hk run commit-msg
    assert_failure
    assert_output --partial "--from-ref"
    run hk run commit-msg --sarif out.sarif
    assert_failure
    assert_output --partial "pass a commit message file"

    printf 'feat: x\n' > msg.txt
    run hk run commit-msg msg.txt --from-ref "$base"
    assert_failure
    assert_output --partial "cannot be combined"
}
