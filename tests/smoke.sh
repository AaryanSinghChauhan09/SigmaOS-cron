#!/usr/bin/env bash
# Smoke tests for sigmaos-cron (SigmaOS-cron)
# Verifies: syntax, help output, unknown-command rejection.
set -u
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
TOOL="$ROOT/sigmaos-cron"
FAIL=0

check() { # check <desc> <cmd...>
    local desc="$1"; shift
    if "$@" >/dev/null 2>&1; then
        echo "ok - $desc"
    else
        echo "not ok - $desc"
        FAIL=$((FAIL + 1))
    fi
}

check "bash -n syntax" bash -n "$TOOL"

out=$("$TOOL" --help 2>&1); rc=$?
if [ "$rc" -eq 0 ] && [ -n "$out" ]; then
    echo "ok - --help exits 0 with output"
else
    echo "not ok - --help (rc=$rc, out empty=$([ -z "$out" ] && echo yes || echo no))"
    FAIL=$((FAIL + 1))
fi

"$TOOL" __sigmaos_no_such_cmd__ >/dev/null 2>&1
rc=$?
if [ "$rc" -ne 0 ]; then
    echo "ok - unknown command rejected (rc=$rc)"
else
    echo "not ok - unknown command accepted"
    FAIL=$((FAIL + 1))
fi

out=$("$TOOL" list --json 2>/dev/null); rc=$?
if [ "$rc" -eq 0 ] && printf '%s' "$out" | grep -q '"entries"'; then
    echo "ok - list --json emits JSON entries"
else
    echo "not ok - list --json (rc=$rc)"
    FAIL=$((FAIL + 1))
fi

out=$("$TOOL" system-list --json 2>/dev/null); rc=$?
if [ "$rc" -eq 0 ] && printf '%s' "$out" | grep -q '"cron_d"' && printf '%s' "$out" | grep -q '"cron_dirs"'; then
    echo "ok - system-list --json emits JSON"
else
    echo "not ok - system-list --json (rc=$rc)"
    FAIL=$((FAIL + 1))
fi

if command -v python3 >/dev/null 2>&1; then
    if printf '%s' "$out" | python3 -c 'import json,sys; json.load(sys.stdin)' 2>/dev/null; then
        echo "ok - system-list --json parses as JSON"
    else
        echo "not ok - system-list --json invalid JSON"
        FAIL=$((FAIL + 1))
    fi
fi

if [ "$FAIL" -eq 0 ]; then
    echo "PASS: all smoke tests passed"
else
    echo "FAIL: $FAIL smoke test(s) failed"
fi
exit "$FAIL"
