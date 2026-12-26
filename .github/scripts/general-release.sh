#!/usr/bin/env bash
# Run after the coordinated dispatch. Never infer success from a tag alone.
set -euo pipefail
version=$(jq -r .version vaidcord-ts/package.json)
tag="sdk-v$version"
test "$(gh api "repos/$GITHUB_REPOSITORY/commits/main" --jq .sha)" = "$GITHUB_SHA"
python3 .github/scripts/check-release.py
assets=$(mktemp -d)
notes="$assets/notes.md"
printf '![VaidCord](https://raw.githubusercontent.com/%s/release-assets/cards/%s.svg)\n\n' "$GITHUB_REPOSITORY" "$tag" > "$notes"
while read -r workflow sdk; do
  [[ -z "$workflow" || "$workflow" == "#"* ]] && continue
  while true; do
    run=$(gh run list --workflow "$workflow" --event workflow_dispatch --commit "$GITHUB_SHA" \
      --limit 1 --json status,conclusion,url)
    if [[ $(jq -r '.[0].status' <<<"$run") == completed ]]; then
      jq -r '.[0].url' <<<"$run"
      test "$(jq -r '.[0].conclusion' <<<"$run")" = success
      break
    fi
    sleep 15
  done
  test "$(gh api "repos/$GITHUB_REPOSITORY/commits/$sdk" --jq .sha)" = "$GITHUB_SHA"
  gh release view "$sdk" --json name,url --jq '"## [\(.name)](\(.url))"' >> "$notes"
  case "$sdk" in
    py-*) lang=py; gh release download "$sdk" -D "$assets" -p '*.whl' -p '*.tar.gz' ;;
    rust-*) lang=rust ;;
    vaidcord-go/*) lang=go ;;
    ts-*) lang=ts; gh release download "$sdk" -D "$assets" -p '*.tgz' ;;
  esac
  echo >> "$notes"
  sed 's/^/- /' "vaidcord-$lang/.release-highlights" >> "$notes"
  echo >> "$notes"
done < .release-cut

printf '[Documentation](https://github.com/%s/tree/%s/docs) · Verify downloads with `sha256sum -c SHA256SUMS`.\n' "$GITHUB_REPOSITORY" "$tag" >> "$notes"
(cd "$assets" && sha256sum *.whl *.tar.gz *.tgz > SHA256SUMS)
python3 .github/scripts/release_card.py --language SDK --version "$version" --tag "$tag" \
  --package VaidCord --out "$assets/release-card.svg" \
  --highlight "$(head -1 vaidcord-py/.release-highlights)" \
  --highlight "$(head -1 vaidcord-rust/.release-highlights)" \
  --highlight "$(head -1 vaidcord-go/.release-highlights)" \
  --highlight "$(head -1 vaidcord-ts/.release-highlights)" \
  --stat 'Python=PyPI' --stat 'Rust=crates.io' --stat 'Go=pkg.go.dev' --stat 'Bun=npm / TypeScript'
bash .github/scripts/publish_card.sh "$assets/release-card.svg" "$tag"
test "$(gh api "repos/$GITHUB_REPOSITORY/commits/main" --jq .sha)" = "$GITHUB_SHA"
flags=(--latest)
if [[ "$version" == *-* ]]; then flags=(--prerelease --latest=false); fi
gh release create "$tag" --target "$GITHUB_SHA" --title "VaidCord General Release $version" \
  --notes-file "$notes" "${flags[@]}" "$assets"/*.whl "$assets"/*.tar.gz "$assets"/*.tgz \
  "$assets/SHA256SUMS" "$assets/release-card.svg"
