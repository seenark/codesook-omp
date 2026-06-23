#!/usr/bin/env node

const path = require("node:path");
const { spawnSync } = require("node:child_process");

const exeExt = process.platform === "win32" ? ".exe" : "";
const binary = path.resolve(__dirname, `../vendor/codesook-omp${exeExt}`);
const result = spawnSync(binary, process.argv.slice(2), { stdio: "inherit" });

if (result.error) {
  console.error(`Failed to run codesook-omp: ${result.error.message}`);
  process.exit(1);
}

if (result.signal) {
  process.kill(process.pid, result.signal);
}

process.exit(result.status ?? 1);
