// Builds the npm packages from prebuilt binaries: one @linefold/insights-<platform>-<arch> per binary found, and
// @linefold/insights (the launcher) depending on all of them at the same version.
//   node npm/pack.mjs <version> <binaries dir> <out dir>
// <binaries dir> holds <platform>-<arch>/linefold-insights[.exe], as the release workflow downloads them.
import { chmodSync, copyFileSync, cpSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";

export const PLATFORMS = ["darwin-arm64", "darwin-x64", "linux-x64", "linux-arm64", "win32-x64"];

const [version, binaries, out] = process.argv.slice(2);
if (!/^\d+\.\d+\.\d+(-[\w.]+)?$/.test(version ?? "") || !binaries || !out) {
  console.error("usage: node npm/pack.mjs <version> <binaries dir> <out dir>");
  process.exit(2);
}
const here = new URL(".", import.meta.url).pathname;
const common = { version, license: "MIT OR Apache-2.0", repository: { type: "git", url: "git+https://github.com/Linefold/linefold-insights.git" } };
rmSync(out, { recursive: true, force: true });

const built = [];
for (const key of PLATFORMS) {
  const [os, cpu] = key.split("-");
  const exe = os === "win32" ? "linefold-insights.exe" : "linefold-insights";
  const from = join(binaries, key, exe);
  if (!existsSync(from)) { console.warn(`skipping ${key}: no ${from}`); continue; }
  const dir = join(out, `insights-${key}`);
  mkdirSync(join(dir, "bin"), { recursive: true });
  copyFileSync(from, join(dir, "bin", exe));
  chmodSync(join(dir, "bin", exe), 0o755);
  writeFileSync(join(dir, "package.json"), JSON.stringify({
    name: `@linefold/insights-${key}`, ...common,
    description: `The linefold-insights binary for ${key}.`, os: [os], cpu: [cpu], files: ["bin"], preferUnplugged: true,
  }, null, 2) + "\n");
  built.push(key);
}
if (built.length === 0) { console.error("no binaries found"); process.exit(1); }

const main = JSON.parse(readFileSync(join(here, "insights/package.json"), "utf8"));
main.version = version;
main.optionalDependencies = Object.fromEntries(PLATFORMS.map(k => [`@linefold/insights-${k}`, version]));
cpSync(join(here, "insights"), join(out, "insights"), { recursive: true });
copyFileSync(join(here, "../README.md"), join(out, "insights/README.md"));
writeFileSync(join(out, "insights/package.json"), JSON.stringify(main, null, 2) + "\n");
console.log(`packed ${version}: @linefold/insights + ${built.join(", ")}${built.length < PLATFORMS.length ? " (not every platform: do not publish this)" : ""}`);
