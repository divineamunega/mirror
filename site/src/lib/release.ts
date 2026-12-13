const REPO = "divineamunega/mirror";
export const RELEASES_PAGE = `https://github.com/${REPO}/releases/latest`;
export const ALL_RELEASES_PAGE = `https://github.com/${REPO}/releases`;
export const REPO_URL = `https://github.com/${REPO}`;

export type PlatformId = "windows" | "macos" | "linux-deb" | "linux-appimage";

export interface PlatformDownload {
  id: PlatformId;
  label: string;
  shortLabel: string;
  arch: string;
  note: string;
  url: string;
  fileName: string | null;
  sizeLabel: string | null;
  sha256Url: string | null;
}

export interface ReleaseInfo {
  tag: string | null;
  releaseUrl: string;
  downloads: Record<PlatformId, PlatformDownload>;
}

interface GitHubAsset {
  name: string;
  size: number;
  browser_download_url: string;
}

interface GitHubRelease {
  tag_name?: string;
  html_url?: string;
  assets?: GitHubAsset[];
}

function formatSize(bytes: number): string {
  const mb = bytes / (1024 * 1024);
  return `${Math.round(mb)}\u00A0MB`;
}

function fallbackRelease(): ReleaseInfo {
  const mk = (
    id: PlatformId,
    label: string,
    shortLabel: string,
    arch: string,
    note: string,
  ): PlatformDownload => ({
    id,
    label,
    shortLabel,
    arch,
    note,
    url: RELEASES_PAGE,
    fileName: null,
    sizeLabel: null,
    sha256Url: null,
  });

  return {
    tag: null,
    releaseUrl: RELEASES_PAGE,
    downloads: {
      windows: mk("windows", "Download for Windows", "Windows", "x64", "No admin needed"),
      macos: mk("macos", "Download for macOS", "macOS", "Apple Silicon", "Drag to Applications"),
      "linux-deb": mk("linux-deb", "Download for Linux (.deb)", "Linux .deb", "amd64", "Ubuntu and Debian"),
      "linux-appimage": mk("linux-appimage", "Download AppImage", "Linux AppImage", "x86_64", "Any Linux"),
    },
  };
}

let cached: Promise<ReleaseInfo> | null = null;

export function getLatestRelease(): Promise<ReleaseInfo> {
  if (!cached) {
    cached = fetchLatestRelease();
  }
  return cached;
}

async function fetchLatestRelease(): Promise<ReleaseInfo> {
  const base = fallbackRelease();
  const headers: Record<string, string> = {
    Accept: "application/vnd.github+json",
    "User-Agent": "mirror-site-build",
  };
  const token = process.env.GITHUB_TOKEN ?? process.env.GH_TOKEN;
  if (token) {
    headers.Authorization = `Bearer ${token}`;
  }

  try {
    const controller = new AbortController();
    const timer = setTimeout(() => controller.abort(), 6000);
    const res = await fetch(`https://api.github.com/repos/${REPO}/releases/latest`, {
      headers,
      signal: controller.signal,
    });
    clearTimeout(timer);

    if (!res.ok) {
      return base;
    }

    const data = (await res.json()) as GitHubRelease;
    const assets = Array.isArray(data.assets) ? data.assets : [];

    const findAsset = (suffix: string): GitHubAsset | undefined =>
      assets.find((a) => a.name.toLowerCase().endsWith(suffix) && !a.name.toLowerCase().endsWith(".sha256"));

    const findSha = (assetName: string): string | null =>
      assets.find((a) => a.name === `${assetName}.sha256`)?.browser_download_url ?? null;

    const assign = (id: PlatformId, suffix: string) => {
      const asset = findAsset(suffix);
      if (!asset) return;
      base.downloads[id] = {
        ...base.downloads[id],
        url: asset.browser_download_url,
        fileName: asset.name,
        sizeLabel: formatSize(asset.size),
        sha256Url: findSha(asset.name),
      };
    };

    assign("windows", "-setup.exe");
    assign("macos", ".dmg");
    assign("linux-deb", ".deb");
    assign("linux-appimage", ".appimage");

    return {
      tag: data.tag_name ?? null,
      releaseUrl: data.html_url ?? RELEASES_PAGE,
      downloads: base.downloads,
    };
  } catch {
    return base;
  }
}
