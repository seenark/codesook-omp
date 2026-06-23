function targetFor(platform = process.platform, arch = process.arch) {
  if (platform === "darwin" && arch === "arm64") {
    return { target: "aarch64-apple-darwin", exeExt: "" };
  }

  if (platform === "darwin" && arch === "x64") {
    return { target: "x86_64-apple-darwin", exeExt: "" };
  }

  if (platform === "linux" && arch === "x64") {
    return { target: "x86_64-unknown-linux-gnu", exeExt: "" };
  }

  if (platform === "linux" && arch === "arm64") {
    return { target: "aarch64-unknown-linux-gnu", exeExt: "" };
  }

  if (platform === "win32" && arch === "x64") {
    return { target: "x86_64-pc-windows-msvc", exeExt: ".exe" };
  }

  throw new Error(`Unsupported platform for codesook-omp: ${platform}-${arch}`);
}

function assetName(version, target, exeExt) {
  return `codesook-omp-v${version}-${target}${exeExt}`;
}

module.exports = {
  assetName,
  targetFor,
};
