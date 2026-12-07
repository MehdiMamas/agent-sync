// Release asset naming convention (relay/README.md, "Release assets").
// `version` is the release version without a leading "v".
//
//   agent-sync_<version>_windows_<arch>-setup.exe        NSIS installer, also the Tauri update bundle
//   agent-sync_<version>_windows_<arch>-setup.exe.sig    its updater signature
//   agent-sync_<version>_darwin_universal.app.tar.gz     macOS update bundle, serves aarch64 and x86_64
//   agent-sync_<version>_darwin_universal.app.tar.gz.sig
//   agent-sync_<version>_linux_<arch>.AppImage           Linux update bundle (beta)
//   agent-sync_<version>_linux_<arch>.AppImage.sig
//   agent-sync_<version>_linux_<arch>.deb                Linux package, for people only
//
// A darwin request first looks for `darwin_<arch>.app.tar.gz`, then for the universal bundle.

import type { ReleaseAsset } from "./github.ts";

export const TARGETS = ["windows", "darwin", "linux"] as const;
export const ARCHES = ["x86_64", "aarch64"] as const;
export type Target = (typeof TARGETS)[number];
export type Arch = (typeof ARCHES)[number];

// Releases up to v2.2.4 are named claude-sync_...; they are still found, after the new names.
const PREFIXES = ["agent-sync", "claude-sync"] as const;

export function bundleNames(version: string, target: Target, arch: Arch): string[] {
  return PREFIXES.flatMap((p) => {
    if (target === "windows") return [`${p}_${version}_windows_${arch}-setup.exe`];
    if (target === "linux") return [`${p}_${version}_linux_${arch}.AppImage`];
    return [`${p}_${version}_darwin_${arch}.app.tar.gz`, `${p}_${version}_darwin_universal.app.tar.gz`];
  });
}

/** The update bundle and its signature for a platform, or null when either is missing. */
export function findBundle(
  assets: readonly ReleaseAsset[],
  version: string,
  target: Target,
  arch: Arch,
): { bundle: ReleaseAsset; sig: ReleaseAsset } | null {
  for (const name of bundleNames(version, target, arch)) {
    const bundle = assets.find((a) => a.name === name);
    const sig = assets.find((a) => a.name === `${name}.sig`);
    if (bundle && sig) return { bundle, sig };
  }
  return null;
}

/** The Windows installer, the macOS .dmg and the Linux AppImage and .deb of a release, for people (the install page). */
export function findInstallers(
  assets: readonly ReleaseAsset[],
  version: string,
): { windows: ReleaseAsset | null; macos: ReleaseAsset | null; linuxAppImage: ReleaseAsset | null; linuxDeb: ReleaseAsset | null } {
  const find = (rest: string) => PREFIXES.map((p) => assets.find((a) => a.name === `${p}_${version}_${rest}`)).find(Boolean) ?? null;
  return {
    windows: find("windows_x86_64-setup.exe"),
    macos: find("darwin_universal.dmg"),
    linuxAppImage: find("linux_x86_64.AppImage"),
    linuxDeb: find("linux_x86_64.deb"),
  };
}

/** The command-line archive for aarch64 Linux and its `.sha256`, or null when either is missing. */
export function findCliArchive(assets: readonly ReleaseAsset[]): ReleaseAsset | null {
  for (const p of PREFIXES) {
    const name = `${p}-cli-aarch64-unknown-linux-gnu.tar.gz`;
    const archive = assets.find((a) => a.name === name);
    if (archive && assets.some((a) => a.name === `${name}.sha256`)) return archive;
  }
  return null;
}
