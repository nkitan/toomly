#!/usr/bin/env bash
# Scan tracked and untracked workspace files for accidental PII or secrets.
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

PATTERNS=(
  '/home/[a-zA-Z0-9._-]+/'
  '/Users/[a-zA-Z0-9._-]+/'
  'BEGIN (RSA|OPENSSH|EC|PGP) PRIVATE KEY'
  'ghp_[A-Za-z0-9]{36}'
  'sk-[A-Za-z0-9]{20,}'
)

FOUND=0
for pat in "${PATTERNS[@]}"; do
  if grep -rnE "$pat" --exclude-dir=.git --exclude-dir=target --exclude=check-pii.sh . ; then
    echo "error: potential PII or secret matched pattern: $pat" >&2
    FOUND=1
  fi
done

if grep -rnE '[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}' --exclude-dir=.git --exclude-dir=target --exclude=check-pii.sh . \
  | grep -vE '@(example\.(com|org|net)|users\.noreply\.github\.com|fsf\.org|toomly\.org)\b' ; then
  echo "error: potential email address found" >&2
  FOUND=1
fi

if [[ "$FOUND" -ne 0 ]]; then
  exit 1
fi

echo "PII hygiene check passed."
