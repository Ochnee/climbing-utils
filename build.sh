#!/usr/bin/env bash
set -euo pipefail

MODE="${1:-dev}"
SW_FILE="public/sw.js"
MANIFEST_FILE="public/manifest.json"
TODAY=$(date +%Y-%m-%d)

CUR_VER=$(sed -n "s/^const BUILD_VERSION = \"\(.*\)\";$/\1/p" "$SW_FILE")
CUR_DATE=${CUR_VER%-*}
CUR_N=${CUR_VER##*-}

if [ "$CUR_DATE" = "$TODAY" ]; then
    NEW_VER="$TODAY-$((CUR_N + 1))"
else
    NEW_VER="$TODAY-1"
fi

sed -i "s/const BUILD_VERSION = \".*\";/const BUILD_VERSION = \"$NEW_VER\";/" "$SW_FILE"

if [ "$MODE" = "deploy" ]; then
    BASE="/climbing-utils"
    PUBLIC_URL="/climbing-utils/"
    sed -i "s|^\\(const BASE = \\).*$|\\1\"$BASE\";|" "$SW_FILE"
    sed -i "s|\"start_url\": \".*\"|\"start_url\": \"$BASE/\"|" "$MANIFEST_FILE"
    sed -i "s|\"scope\": \".*\"|\"scope\": \"$BASE/\"|" "$MANIFEST_FILE"
    echo "Building v$NEW_VER for $PUBLIC_URL..."
else
    BASE=""
    PUBLIC_URL="/"
    sed -i "s|^\\(const BASE = \\).*$|\\1\"$BASE\";|" "$SW_FILE"
    sed -i "s|\"start_url\": \".*\"|\"start_url\": \"$PUBLIC_URL\"|" "$MANIFEST_FILE"
    sed -i "s|\"scope\": \".*\"|\"scope\": \"$PUBLIC_URL\"|" "$MANIFEST_FILE"
    echo "Building v$NEW_VER for dev..."
fi

trunk build --public-url "$PUBLIC_URL"

echo ""
echo "Done. Version $NEW_VER built to dist/ (mode: $MODE)"
