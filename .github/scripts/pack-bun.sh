#!/usr/bin/env bash
# Run from vaidcord-ts. Keep the tested archive in the working directory.
set -euo pipefail
archive=$(npm pack --ignore-scripts --silent)
tmp=$(mktemp -d)
npm install --prefix "$tmp" --ignore-scripts --no-audit --no-fund --no-package-lock "$PWD/$archive"
(
  cd "$tmp"
  bun -e '
    import {Client, MockCord, Form, Intents, messageGuard} from "vaidcord";
    const gateway = new Client("MOCK").gateway({intents: Intents.textCommands()});
    gateway.use(messageGuard());
    if (new Form("Join", "name").advance() !== "Join:name" || !new MockCord().webhook()) throw Error("invalid package");
  '
)
npm publish "$archive" --ignore-scripts --access public --tag next --dry-run
