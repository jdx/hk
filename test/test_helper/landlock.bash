#!/usr/bin/env bash

# landlock_abi: the Landlock ABI version the kernel reports, or 0. Asked with
# landlock_create_ruleset(NULL, 0, LANDLOCK_CREATE_RULESET_VERSION), syscall
# 444 on every architecture. Without python3 it falls back to asking hk.
landlock_abi() {
    if command -v python3 >/dev/null; then
        python3 -c 'import ctypes; print(max(ctypes.CDLL(None, use_errno=True).syscall(444, None, 0, 1), 0))'
    elif hk __sandbox-exec -- true 2>/dev/null; then
        echo 3
    else
        echo 0
    fi
}
