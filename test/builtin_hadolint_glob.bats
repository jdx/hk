#!/usr/bin/env bats
setup() {
    load 'test_helper/common_setup'
    _common_setup
}
teardown() {
    _common_teardown
}

@test "hadolint selects Dockerfile and Containerfile names, not files in like-named directories" {
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl" as Builtins
hooks {
  ["check"] {
    steps {
      ["hadolint"] = Builtins.hadolint
    }
  }
}
PKL
    # A stand-in hadolint that records the files it was given.
    mkdir -p fakebin
    cat <<'SH' > fakebin/hadolint
#!/bin/sh
printf '%s\n' "$@" > "$HK_TEST_HADOLINT_ARGS"
SH
    chmod +x fakebin/hadolint

    # `lower/` keeps `dockerfile` apart from `Dockerfile` on case-insensitive filesystems.
    mkdir -p sub lower dockerfiles Dockerfiles.d containerfiles
    for f in Dockerfile Dockerfile-prod Dockerfile.dev app.Dockerfile x.dockerfile \
        lower/dockerfile Containerfile containerfile.dev sub/api.Containerfile \
        dockerfiles/run.sh Dockerfiles.d/notes.txt containerfiles/x.py \
        Dockerfile.dockerignore README.md; do
        echo "FROM debian:12" > "$f"
    done
    git add -A

    export HK_TEST_HADOLINT_ARGS="$BATS_TEST_TMPDIR/hadolint-args"
    PATH="$PWD/fakebin:$PATH" run hk check --all
    assert_success
    run env LC_ALL=C sort "$HK_TEST_HADOLINT_ARGS"
    assert_output "Containerfile
Dockerfile
Dockerfile-prod
Dockerfile.dev
app.Dockerfile
containerfile.dev
lower/dockerfile
sub/api.Containerfile
x.dockerfile"
}
