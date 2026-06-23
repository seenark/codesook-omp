# Release Target Pruning Design

## Summary
Remove Windows x86_64 and macOS x86_64 from both GitHub release artifacts and npm install support. After this change, the project will only publish and install prebuilt binaries for Linux x86_64, Linux arm64, and macOS arm64.

## Goal
Make the release surface match the platforms we intend to support:

- `x86_64-unknown-linux-gnu`
- `aarch64-unknown-linux-gnu`
- `aarch64-apple-darwin`

The following platforms become unsupported:

- `x86_64-apple-darwin`
- `x86_64-pc-windows-msvc`

## Current State
The release workflow currently builds five targets in `.github/workflows/release.yml`, including:

- macOS x86_64 on `macos-13`
- Windows x86_64 on `windows-latest`

The npm package currently advertises both unsupported platforms through `npm/scripts/platform.cjs`, and tests in `npm/scripts/platform.test.cjs` assert that they are supported.

## Decision
Use a hard cutover.

This change will remove unsupported targets everywhere instead of leaving partial support or broken install paths.

## Design

### 1. Release workflow
Update `.github/workflows/release.yml` so the build matrix contains only the three supported targets.

Implications:

- Remove the `macos-13` matrix entry for `x86_64-apple-darwin`
- Remove the `windows-latest` matrix entry for `x86_64-pc-windows-msvc`
- Remove Windows-only packaging steps if they become unreachable after the matrix reduction
- Keep asset naming and checksum generation unchanged for the remaining targets

### 2. npm platform resolution
Update `npm/scripts/platform.cjs` so `targetFor(platform, arch)` recognizes only:

- `darwin` + `arm64`
- `linux` + `x64`
- `linux` + `arm64`

For `darwin/x64` and `win32/x64`, `targetFor()` must throw the existing unsupported-platform error shape:

`Unsupported platform for codesook-omp: <platform>-<arch>`

This keeps failure behavior explicit and immediate during installation.

### 3. Test updates
Update `npm/scripts/platform.test.cjs` to reflect the new support contract.

Required test changes:

- Remove positive mapping assertions for `darwin/x64` and `win32/x64`
- Add rejection assertions for `darwin/x64` and `win32/x64`
- Keep existing assertions for the remaining supported platforms

## Alternatives Considered

### Stop publishing artifacts but keep npm support
Rejected. The installer would still claim support for platforms with no corresponding release assets, producing a worse failure mode.

### Alias unsupported platforms to another binary
Rejected. Mapping to a different target would rely on invalid assumptions about runtime compatibility and would risk broken installs.

## User-visible Behavior
After this change:

- GitHub releases will no longer include Windows x86_64 or macOS x86_64 artifacts
- `npm install` on `darwin/x64` and `win32/x64` will fail fast with an explicit unsupported-platform error
- Existing supported platforms continue to behave as they do today

## Verification
Targeted verification is sufficient:

- Run `node --test npm/scripts/*.test.cjs`
- Confirm tests cover both supported mappings and unsupported-platform failures for the removed targets

No broader release simulation is required for this change because the workflow edit is a matrix reduction and the runtime contract is concentrated in the npm platform resolver.

## Non-goals
This change does not:

- Add new platforms
- Introduce source builds as a fallback on unsupported systems
- Change release naming conventions for remaining assets
- Change the install flow for supported platforms
