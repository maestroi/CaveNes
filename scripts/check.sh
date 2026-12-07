#!/bin/sh
# Run workspace tests, print only failures. Exit non-zero on failure.
out=$(cargo test --workspace 2>&1)
code=$?
echo "$out" | grep -E "(FAILED|error\[|mismatch|panic|failures:)" || true
exit $code
