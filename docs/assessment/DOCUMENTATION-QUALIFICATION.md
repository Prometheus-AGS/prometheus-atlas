# Documentation publication qualification — 2026-12-26
This documentation-only change preserves Atlas's existing qualified binaries and the unresolved canonical KBD evidence-admission status. No service or product build was rerun.

- Official KnowMe marks, palette and Space Grotesk/Roboto/Inter/JetBrains Mono typography; responsive Flat 2.0 styling, contrast-adjusted links, visible keyboard focus and reduced motion.
- Ten reviewed Markdown pages in docs/public; internal source classes excluded from the publication artifact.
- Docusaurus 3.10.1 frozen package lock and Node 24. Initial Mermaid static generation failed because the search plugin installed a second Docusaurus theme-common 3.10.2 context. The documented fix pins shared theme/common and content-docs packages to 3.10.1 and points the search plugin at the actual public document directory. Clean npm ci and production build passed.
- Eleven expected routes including home, local search index, strict internal link validation, and source/output privacy scan passed.
- Real Chromium browser: desktop light 1440x900 and mobile dark 390x844, landing-to-doc-to-theory navigation, SVG diagram render, no horizontal page overflow, no page errors, and local search results for "snapshot" passed. Visual inspection completed for both layouts. This is targeted UI evidence, not full WCAG certification.
- GitHub Pages publication and repository homepage require their own observed deployment record; local build does not prove live hosting.
