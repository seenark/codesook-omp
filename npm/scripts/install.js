#!/usr/bin/env node

const fs = require("node:fs");
const fsp = require("node:fs/promises");
const https = require("node:https");
const path = require("node:path");

const { assetName, targetFor } = require("./platform.cjs");

const rootDir = path.resolve(__dirname, "../..");
const vendorDir = path.resolve(__dirname, "../vendor");

async function chmodIfNeeded(filePath) {
  if (process.platform !== "win32") {
    await fsp.chmod(filePath, 0o755);
  }
}

async function downloadFile(url, destination, redirectsRemaining = 10) {
  await new Promise((resolve, reject) => {
    const request = https.get(url, (response) => {
      const { statusCode = 0, headers } = response;

      if ([301, 302, 303, 307, 308].includes(statusCode)) {
        response.resume();

        if (redirectsRemaining <= 0 || !headers.location) {
          reject(new Error(`Failed to download codesook-omp binary from ${url}: HTTP ${statusCode}`));
          return;
        }

        const nextUrl = new URL(headers.location, url).toString();
        downloadFile(nextUrl, destination, redirectsRemaining - 1).then(resolve, reject);
        return;
      }

      if (statusCode < 200 || statusCode >= 300) {
        response.resume();
        reject(new Error(`Failed to download codesook-omp binary from ${url}: HTTP ${statusCode}`));
        return;
      }

      const output = fs.createWriteStream(destination);
      output.on("error", reject);
      response.on("error", reject);
      output.on("finish", () => {
        output.close((closeError) => {
          if (closeError) {
            reject(closeError);
            return;
          }

          resolve();
        });
      });
      response.pipe(output);
    });

    request.on("error", reject);
  });
}

async function main() {
  const packageJson = JSON.parse(await fsp.readFile(path.join(rootDir, "package.json"), "utf8"));
  const version = packageJson.version;
  const repo = process.env.CODESOOK_OMP_GITHUB_REPOSITORY || "codesook/codesook-omp";
  const override = process.env.CODESOOK_OMP_BINARY_OVERRIDE;
  const overrideExeExt = process.platform === "win32" ? ".exe" : "";
  const overrideVendorPath = path.join(vendorDir, `codesook-omp${overrideExeExt}`);

  await fsp.mkdir(vendorDir, { recursive: true });

  if (override) {
    await fsp.copyFile(override, overrideVendorPath);
    await chmodIfNeeded(overrideVendorPath);
    return;
  }

  const { target, exeExt } = targetFor();
  const vendorPath = path.join(vendorDir, `codesook-omp${exeExt}`);
  const url = `https://github.com/${repo}/releases/download/v${version}/${assetName(version, target, exeExt)}`;
  await downloadFile(url, vendorPath);
  await chmodIfNeeded(vendorPath);
}

main().catch(async (error) => {
  try {
    await fsp.rm(path.join(vendorDir, "codesook-omp"), { force: true });
    await fsp.rm(path.join(vendorDir, "codesook-omp.exe"), { force: true });
  } catch {
    // Ignore cleanup failures.
  }

  console.error(error.message);
  process.exit(1);
});
