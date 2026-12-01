import { readFileSync } from "node:fs";

export const repository = "https://github.com/ANSHSINGH050404/rex";
export const targets = [
  { id: "windows-x64", name: "Windows", architecture: "x64", format: ".exe", install: "Run the installer to add Rex to your Start menu." },
  { id: "linux-x64", name: "Linux", architecture: "x64", format: ".AppImage", install: "Make the AppImage executable, then open it." },
  { id: "macos-arm64", name: "macOS", architecture: "Apple Silicon", format: ".zip", install: "Unzip the download and move Rex.app to Applications." },
] as const;

type Target = (typeof targets)[number]["id"];
type Release = { version: string; packages: Record<Target, { url: string; sha256: string }> };

export function readRelease(): Release | null {
  let content: string;
  try {
    content = readFileSync("release.json", "utf8");
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code === "ENOENT") return null;
    throw error;
  }

  const release = JSON.parse(content) as Release;
  if (typeof release.version !== "string" || !/^\d+\.\d+\.\d+$/.test(release.version)) {
    throw new Error("Expected a stable release version such as 0.1.0.");
  }

  for (const target of targets) {
    const artifact = release.packages?.[target.id];
    const prefix = `${repository}/releases/download/v${release.version}/`;
    if (
      !artifact || typeof artifact.url !== "string" ||
      !artifact.url.startsWith(prefix) ||
      !/^[a-zA-Z0-9._-]+$/.test(artifact.url.slice(prefix.length)) ||
      !artifact.url.endsWith(target.format) ||
      !/^[a-f0-9]{64}$/i.test(artifact.sha256)
    ) {
      throw new Error(`Invalid or missing release artifact for ${target.id}.`);
    }
  }

  return release;
}
