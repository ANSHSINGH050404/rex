# Rex download site

The production site is deployed to [Vercel](https://rex-two-pi.vercel.app). The Vercel project is linked to this GitHub repository with `site` as its root directory.

Run `npm ci` and `npm run dev` from this directory. `npm run build` exports the site to `out/`. To verify a GitHub project-page build locally, use `NEXT_PUBLIC_BASE_PATH=/rex npm run build`.

The site shows a pre-release state until a stable release supplies `release.json`. To preview the download links locally, place that manifest in this directory before building. The site accepts the following fields from the shared release manifest.

- `version` is the stable version without its `v` prefix.
- `packages` contains entries for `windows-x64`, `linux-x64`, and `macos-arm64`.
- Each entry contains the final GitHub Release asset `url` and its hexadecimal `sha256`.

Set the repository's Pages source to **GitHub Actions**, then run **Deploy download site**. The workflow also runs for published stable release events. If the future release pipeline publishes with the built-in `GITHUB_TOKEN`, have it explicitly dispatch the site workflow after publication, since token-created release events do not start another workflow.
