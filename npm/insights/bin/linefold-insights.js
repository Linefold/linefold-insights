#!/usr/bin/env node
// Runs the prebuilt binary npm installed for this machine (@linefold/insights-<platform>-<arch>, an optional dependency).
const { spawnSync } = require("node:child_process");

const key = `${process.platform}-${process.arch}`;
const exe = process.platform === "win32" ? "linefold-insights.exe" : "linefold-insights";
let bin = process.env.LINEFOLD_INSIGHTS_BINARY; // a local build, for testing the launcher
if (!bin) {
  try {
    bin = require.resolve(`@linefold/insights-${key}/bin/${exe}`);
  } catch {
    console.error(`@linefold/insights has no prebuilt binary for ${key}.
Supported: darwin-arm64, darwin-x64, linux-x64, linux-arm64, win32-x64.
If yours is one of them, npm skipped the optional dependency: reinstall without --no-optional / --omit=optional.
Or build it: cargo install --git https://github.com/Linefold/linefold-insights`);
    process.exit(1);
  }
}
const run = spawnSync(bin, process.argv.slice(2), { stdio: "inherit" });
if (run.error) { console.error(`could not run ${bin}: ${run.error.message}`); process.exit(1); }
process.exit(run.status ?? 1);
