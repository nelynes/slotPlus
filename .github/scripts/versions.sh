#!/usr/bin/env bash
# slotPlus's versions.json, which a slotPlus card checks for updates: the latest release
# with a zip for each edition (ultra and core), and BaseOS as Slot publishes it. Until 3.3 a
# release also had slot-plus.zip, Ultra under its 3.0 name, listed as plus.
set -eu

BASEOS_REPO="${BASEOS_REPO:-pvaibhav/BaseOS}"
LIVE="${LIVE:-https://nelynes.github.io/slotPlus/versions.json}"

stable=$(gh release view --repo "$SLOT_REPO" --json tagName,assets | jq '
  .tagName as $t | ($t | ltrimstr("v")) as $v
  | def zip($name): first(.assets[] | select(.name == $name))
      | {zip: .name, size: .size, sha256: (.digest | ltrimstr("sha256:"))};
  {version: $v, tag: $t, ultra: zip("slot-plusultra.zip")}
  + ([zip("slot-core.zip")] | if length > 0 then {core: .[0]} else {} end)')
echo "$stable" | jq -e '[.ultra.sha256] + (if .core then [.core.sha256] else [] end)
  | all(test("^[0-9a-f]{64}$"))' > /dev/null

baseos_release() {
  gh release view --repo "$BASEOS_REPO" --json tagName,isPrerelease,assets | jq -e '
    select(.isPrerelease == false)
    | .tagName as $t | ($t | ltrimstr("v")) as $v
    | select($v | test("^[0-9]+\\.[0-9]+\\.[0-9]+$"))
    | [.assets[] | select(.name | test("^baseos-[a-z0-9]+-\($v | gsub("\\."; "\\."))\\.bosupd$"))] as $files
    | select(($files | length) > 0)
    | select(all($files[]; .state == "uploaded" and (.digest // "" | test("^sha256:[0-9a-f]{64}$"))))
    | {version: $v, tag: $t, files: ($files | map({
        key: (.name | capture("^baseos-(?<t>[a-z0-9]+)-").t),
        value: {name: .name, size: .size, sha256: (.digest | ltrimstr("sha256:"))}
      }) | from_entries)}'
}

live_baseos() {
  curl -fsS "$LIVE" | jq -e '.baseos | select(.version | test("^[0-9]+\\.[0-9]+\\.[0-9]+$"))'
}

if ! baseos=$(baseos_release 2>/dev/null); then
  echo "::warning::No usable stable BaseOS release in $BASEOS_REPO, keeping the live entry"
  baseos=$(live_baseos 2>/dev/null) || baseos=null
fi

jq -n --argjson stable "$stable" --argjson baseos "$baseos" \
  '{stable: $stable} + (if $baseos == null then {} else {baseos: $baseos} end)' > "$OUT"
cat "$OUT"
