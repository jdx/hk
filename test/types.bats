#!/usr/bin/env bats

setup() {
    load 'test_helper/common_setup'
    _common_setup
}
teardown() {
    _common_teardown
}

@test "types: matches python files by extension" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"

hooks {
  ["check"] {
    steps {
      ["python"] {
        types = List("python")
        check = "echo {{ files }}"
      }
    }
  }
}
EOF
    git init
    git add -A
    git commit -m "init"

    echo "print('hello')" > test.py
    echo "console.log('hello')" > test.js
    git add test.py test.js

    run hk check
    assert_success
    assert_output --partial "test.py"
    refute_output --partial "test.js"
}

@test "types: matches python files by shebang" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"

hooks {
  ["check"] {
    steps {
      ["python"] {
        types = List("python")
        check = "echo {{ files }}"
      }
    }
  }
}
EOF
    git init
    git add -A
    git commit -m "init"

    cat > script <<'SCRIPT'
#!/usr/bin/env python3
print('hello')
SCRIPT
    chmod +x script
    git add script

    run hk check
    assert_success
    assert_output --partial "script"
}

@test "types: matches env shebangs that carry env options or assignments" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"

hooks {
  ["check"] {
    steps {
      ["python"] {
        types = List("python")
        check = "echo PYTHON {{ files }}"
      }
    }
  }
}
EOF
    git init
    git add -A
    git commit -m "init"

    printf '#!/usr/bin/env -S python3 -u\nprint(1)\n' > split-string
    printf '#!/usr/bin/env FOO=1 python3\nprint(1)\n' > assignment
    printf '#! /usr/bin/env python3\nprint(1)\n' > spaced
    printf '#!/usr/bin/env\tpython3\nprint(1)\n' > tabbed
    printf '#!/usr/bin/env -S ruby\nputs 1\n' > ruby-script
    chmod +x split-string assignment spaced tabbed ruby-script
    git add split-string assignment spaced tabbed ruby-script

    run hk check
    assert_success
    assert_output --partial "split-string"
    assert_output --partial "assignment"
    assert_output --partial "spaced"
    assert_output --partial "tabbed"
    refute_output --partial "ruby-script"
}

@test "types: matches lua and versioned interpreters by shebang" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"

hooks {
  ["check"] {
    steps {
      ["lua"] {
        types = List("lua")
        check = "echo LUA {{ files }}"
      }
    }
  }
}
EOF
    git init
    git add -A
    git commit -m "init"

    printf '#!/usr/bin/env lua\nprint(1)\n' > plain-lua
    printf '#!/usr/bin/env lua5.4\nprint(1)\n' > versioned-lua
    printf '#!/usr/bin/env luajit\nprint(1)\n' > jit-lua
    printf '#!/usr/bin/env python3\nprint(1)\n' > py-script
    chmod +x plain-lua versioned-lua jit-lua py-script
    git add plain-lua versioned-lua jit-lua py-script

    run hk check
    assert_success
    assert_output --partial "plain-lua"
    assert_output --partial "versioned-lua"
    assert_output --partial "jit-lua"
    refute_output --partial "py-script"
}

@test "types: matches deno and bun scripts by runtime, not language" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"

hooks {
  ["check"] {
    steps {
      ["runtimes"] {
        types = List("deno", "bun")
        check = "echo RUNTIME {{ files }}"
      }
      ["js"] {
        types = List("javascript")
        check = "echo JS {{ files }}"
      }
    }
  }
}
EOF
    git init
    git add -A
    git commit -m "init"

    printf '#!/usr/bin/env -S deno run --allow-net\nconsole.log(1)\n' > deno-script
    printf '#!/usr/bin/env bun\nconsole.log(1)\n' > bun-script
    printf '#!/usr/bin/env node\nconsole.log(1)\n' > node-script
    chmod +x deno-script bun-script node-script
    git add deno-script bun-script node-script

    run hk check
    assert_success
    assert_output --partial "RUNTIME bun-script deno-script"
    assert_output --partial "JS node-script"
    refute_output --partial "RUNTIME bun-script deno-script node-script"
    refute_output --partial "JS deno-script"
    refute_output --partial "JS bun-script"
}

@test "types: matches shell scripts by shebang" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"

hooks {
  ["check"] {
    steps {
      ["shell"] {
        types = List("shell")
        check = "echo {{ files }}"
      }
    }
  }
}
EOF
    git init
    git add -A
    git commit -m "init"

    cat > script.sh <<'SCRIPT'
#!/bin/bash
echo hello
SCRIPT
    chmod +x script.sh

    cat > noscript <<'SCRIPT'
print('not a shell script')
SCRIPT

    git add script.sh noscript

    run hk check
    assert_success
    assert_output --partial "script.sh"
    refute_output --partial "noscript"
}

@test "types: matches zsh startup files by name" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"

hooks {
  ["check"] {
    steps {
      ["zsh"] {
        types = List("zsh")
        check = "echo {{ files }}"
      }
    }
  }
}
EOF
    git init
    git add -A
    git commit -m "init"

    echo "setopt extendedglob" > .zshrc
    echo "setopt extendedglob" > zshrc.txt
    git add .zshrc zshrc.txt

    run hk check
    assert_success
    assert_output --partial ".zshrc"
    refute_output --partial "zshrc.txt"
}

@test "types: OR logic - matches any type" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"

hooks {
  ["check"] {
    steps {
      ["scripts"] {
        types = List("python", "shell")
        check = "echo {{ files }}"
      }
    }
  }
}
EOF
    git init
    git add -A
    git commit -m "init"

    echo "print('hello')" > test.py
    cat > test.sh <<'SCRIPT'
#!/bin/bash
echo hello
SCRIPT
    echo "console.log('hello')" > test.js

    git add test.py test.sh test.js

    run hk check
    assert_success
    assert_output --partial "test.py"
    assert_output --partial "test.sh"
    refute_output --partial "test.js"
}

@test "types: combines with glob patterns" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"

hooks {
  ["check"] {
    steps {
      ["python-in-src"] {
        glob = "src/**/*"
        types = List("python")
        check = "echo {{ files }}"
      }
    }
  }
}
EOF
    git init
    git add -A
    git commit -m "init"

    mkdir -p src lib
    echo "print('hello')" > src/test.py
    echo "print('hello')" > lib/test.py
    echo "console.log('hello')" > src/test.js

    git add src lib

    run hk check
    assert_success
    assert_output --partial "src/test.py"
    refute_output --partial "lib/test.py"
    refute_output --partial "src/test.js"
}

@test "types: matches javascript and typescript" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"

hooks {
  ["check"] {
    steps {
      ["js-ts"] {
        types = List("javascript", "typescript")
        check = "echo {{ files }}"
      }
    }
  }
}
EOF
    git init
    git add -A
    git commit -m "init"

    echo "const x = 1;" > test.js
    echo "const x: number = 1;" > test.ts
    echo "print('hello')" > test.py

    git add test.js test.ts test.py

    run hk check
    assert_success
    assert_output --partial "test.js"
    assert_output --partial "test.ts"
    refute_output --partial "test.py"
}

@test "match_any: ORs glob and type selectors" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"

hooks {
  ["check"] {
    steps {
      ["shell"] {
        match_any = List(
          new FileSelector { glob = List("**/*.bats") },
          new FileSelector { types = List("sh", "bash") }
        )
        check = "echo {{ files }}"
      }
    }
  }
}
EOF
    git init
    git add -A
    git commit -m "init"

    echo "echo bats" > extension-only.bats
    cat > extensionless <<'SCRIPT'
#!/bin/sh
echo shell
SCRIPT
    echo "print('not shell')" > test.py
    cat > fish-script <<'SCRIPT'
#!/usr/bin/env fish
echo fish
SCRIPT
    git add extension-only.bats extensionless fish-script test.py

    run hk check
    assert_success
    assert_output --partial "extension-only.bats"
    assert_output --partial "extensionless"
    refute_output --partial "fish-script"
    refute_output --partial "test.py"
}

@test "match_any: ANDs glob and types within each selector" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"

hooks {
  ["check"] {
    steps {
      ["python-in-src"] {
        match_any = List(
          new FileSelector {
            glob = "src/**/*"
            types = List("python")
          }
        )
        check = "echo {{ files }}"
      }
    }
  }
}
EOF
    git init
    git add -A
    git commit -m "init"

    mkdir -p src lib
    echo "print('hello')" > src/test.py
    echo "console.log('hello')" > src/test.js
    echo "print('hello')" > lib/test.py
    git add src lib

    run hk check
    assert_success
    assert_output --partial "src/test.py"
    refute_output --partial "src/test.js"
    refute_output --partial "lib/test.py"
}

@test "types: detect_private_key checks a file that starts with a private key" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl"

hooks {
  ["check"] {
    steps {
      ["detect_private_key"] = Builtins.detect_private_key
    }
  }
}
EOF
    printf -- '-----BEGIN %s-----\nMIIEvQ==\n-----END %s-----\n' \
        "PRIVATE KEY" "PRIVATE KEY" > id_rsa
    git add -A

    run hk check --all
    assert_failure
    assert_output --partial "Private keys detected in files"
    assert_output --partial "id_rsa"
}
