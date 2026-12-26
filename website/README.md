# Atlas documentation site

The site publishes only the reviewed Markdown in `../docs/public` and the explicitly reviewed site assets. Internal specifications, project journals, source metadata, and verification receipts remain in the repository and are not included in the Pages artifact.

From this directory: `npm ci && npm run build && npm run verify`. Use `npm run start` for authoring. The production URL and base path can be set with SITE_URL and BASE_URL. Build preview with the same base path as the deployed site. The GitHub Pages workflow builds on main and previews pull requests without deployment.

KnowMe visual assets are the official light/dark marks. Palette and typography are sourced from the KnowMe brand guide, with a contrast-adjusted accessible Ember link color.
