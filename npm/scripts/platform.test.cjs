const test = require("node:test");
const assert = require("node:assert/strict");

const { assetName, targetFor } = require("./platform.cjs");

test("maps darwin arm64", () => {
  assert.deepEqual(targetFor("darwin", "arm64"), {
    target: "aarch64-apple-darwin",
    exeExt: "",
  });
});

test("maps darwin x64", () => {
  assert.deepEqual(targetFor("darwin", "x64"), {
    target: "x86_64-apple-darwin",
    exeExt: "",
  });
});

test("maps linux x64", () => {
  assert.deepEqual(targetFor("linux", "x64"), {
    target: "x86_64-unknown-linux-gnu",
    exeExt: "",
  });
});

test("maps linux arm64", () => {
  assert.deepEqual(targetFor("linux", "arm64"), {
    target: "aarch64-unknown-linux-gnu",
    exeExt: "",
  });
});

test("maps win32 x64", () => {
  assert.deepEqual(targetFor("win32", "x64"), {
    target: "x86_64-pc-windows-msvc",
    exeExt: ".exe",
  });
});

test("rejects unsupported linux arm", () => {
  assert.throws(
    () => targetFor("linux", "arm"),
    new Error("Unsupported platform for codesook-omp: linux-arm"),
  );
});

test("builds raw asset name", () => {
  assert.equal(
    assetName("0.1.0", "aarch64-apple-darwin", ""),
    "codesook-omp-v0.1.0-aarch64-apple-darwin",
  );
});
