import { sitePath } from "./paths";

export interface GuideMeta {
  slug: string;
  entryId: string;
  href: `/${string}`;
  title: string;
  navTitle: string;
  summary: string;
  /** How long it takes, "Start here", or nothing for a how-to. */
  duration: string;
}

export const GUIDES: GuideMeta[] = [
  {
    slug: "",
    entryId: "readme",
    href: "/guides/",
    title: "Getting verses into your software",
    navTitle: "Setup overview",
    summary:
      "How Mirror connects over your church network, what the status strip means, and troubleshooting.",
    duration: "Start here",
  },
  {
    slug: "obs",
    entryId: "obs-setup",
    href: "/guides/obs/",
    title: "Set up OBS with Mirror",
    navTitle: "OBS Studio",
    summary:
      "Install DistroAV, add the Mirror NDI source, key verses over cameras, and keep text sharp.",
    duration: "5 minutes",
  },
  {
    slug: "vmix",
    entryId: "vmix-setup",
    href: "/guides/vmix/",
    title: "Set up vMix with Mirror",
    navTitle: "vMix",
    summary:
      "Add Mirror directly through vMix's built-in NDI receiver and match your video format.",
    duration: "5 minutes",
  },
  {
    slug: "propresenter",
    entryId: "propresenter-setup",
    href: "/guides/propresenter/",
    title: "Set up ProPresenter with Mirror",
    navTitle: "ProPresenter 7",
    summary:
      "Configure Mirror as a video input in ProPresenter 7 and send it to your audience screens.",
    duration: "5 minutes",
  },
  {
    slug: "history",
    entryId: "history",
    href: "/guides/history/",
    title: "Going back to a verse",
    navTitle: "Going back to a verse",
    summary:
      "Recall any of the last nine verses you looked up with one shortcut, and clear them before a new service.",
    duration: "",
  },
];

export function getGuideMeta(slug: string): GuideMeta {
  const meta = GUIDES.find((g) => g.slug === slug);
  if (!meta) {
    throw new Error(`Unknown guide slug: ${slug}`);
  }
  return meta;
}

const GUIDE_LINKS: Record<string, `/${string}`> = {
  "README.md": "/guides/",
  "obs-setup.md": "/guides/obs/",
  "vmix-setup.md": "/guides/vmix/",
  "propresenter-setup.md": "/guides/propresenter/",
  "history.md": "/guides/history/",
};

const NDI_ROUTING_SVG = `<figure class="guide-diagram">
  <svg viewBox="0 0 760 220" role="img" aria-label="Mirror sends one NDI source over the network to OBS, vMix, and ProPresenter, which feed projectors and the stream." xmlns="http://www.w3.org/2000/svg">
    <defs>
      <marker id="ndi-arrow" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse">
        <path d="M 1 1 L 9 5 L 1 9 z" fill="var(--color-muted)" />
      </marker>
    </defs>
    <rect x="12" y="72" width="196" height="76" rx="8" fill="var(--color-paper-3)" stroke="var(--color-accent)" stroke-width="1.5" />
    <text x="110" y="104" text-anchor="middle" fill="var(--color-ink)" font-size="16" font-weight="600" font-family="var(--font-body)">Mirror</text>
    <text x="110" y="128" text-anchor="middle" fill="var(--color-muted)" font-size="12.5" font-family="var(--font-code)">NDI source “Mirror”</text>
    <path d="M 208 110 C 260 110 264 42 316 42" fill="none" stroke="var(--color-rule-strong)" stroke-width="1.5" marker-end="url(#ndi-arrow)" />
    <path d="M 208 110 L 316 110" fill="none" stroke="var(--color-rule-strong)" stroke-width="1.5" marker-end="url(#ndi-arrow)" />
    <path d="M 208 110 C 260 110 264 178 316 178" fill="none" stroke="var(--color-rule-strong)" stroke-width="1.5" marker-end="url(#ndi-arrow)" />
    <text x="262" y="98" text-anchor="middle" fill="var(--color-muted)" font-size="12" font-family="var(--font-body)">network</text>
    <rect x="322" y="18" width="144" height="48" rx="6" fill="var(--color-paper-2)" stroke="var(--color-rule)" stroke-width="1.25" />
    <text x="394" y="47" text-anchor="middle" fill="var(--color-ink)" font-size="14.5" font-weight="600" font-family="var(--font-body)">OBS</text>
    <rect x="322" y="86" width="144" height="48" rx="6" fill="var(--color-paper-2)" stroke="var(--color-rule)" stroke-width="1.25" />
    <text x="394" y="115" text-anchor="middle" fill="var(--color-ink)" font-size="14.5" font-weight="600" font-family="var(--font-body)">vMix</text>
    <rect x="322" y="154" width="144" height="48" rx="6" fill="var(--color-paper-2)" stroke="var(--color-rule)" stroke-width="1.25" />
    <text x="394" y="183" text-anchor="middle" fill="var(--color-ink)" font-size="14.5" font-weight="600" font-family="var(--font-body)">ProPresenter</text>
    <path d="M 466 42 C 510 42 512 110 554 110" fill="none" stroke="var(--color-rule-strong)" stroke-width="1.5" marker-end="url(#ndi-arrow)" />
    <path d="M 466 110 L 554 110" fill="none" stroke="var(--color-rule-strong)" stroke-width="1.5" marker-end="url(#ndi-arrow)" />
    <path d="M 466 178 C 510 178 512 110 554 110" fill="none" stroke="var(--color-rule-strong)" stroke-width="1.5" marker-end="url(#ndi-arrow)" />
    <rect x="560" y="76" width="188" height="68" rx="8" fill="var(--color-paper-3)" stroke="var(--color-rule-strong)" stroke-width="1.25" />
    <text x="654" y="106" text-anchor="middle" fill="var(--color-ink)" font-size="14.5" font-weight="600" font-family="var(--font-body)">Projectors</text>
    <text x="654" y="126" text-anchor="middle" fill="var(--color-ink-2)" font-size="14" font-family="var(--font-body)">and stream</text>
  </svg>
  <figcaption>One Mirror NDI source can feed several receivers on the same church network at once.</figcaption>
</figure>`;

/**
 * Adapts Astro's rendered Markdown HTML from docs/user/*.md for the web:
 * removes the duplicate H1 (rendered in the page header), rewrites relative
 * .md links to /guides/... routes, wraps tables for narrow screens, styles
 * numbered steps, and replaces the mermaid flowchart with an inline SVG.
 */
export function enhanceGuideHtml(rawHtml: string): string {
  return rawHtml
    .replace(/^\s*<h1[^>]*>[\s\S]*?<\/h1>\s*/i, "")
    .replace(
      /<pre><code class="language-mermaid">[\s\S]*?<\/code><\/pre>/g,
      NDI_ROUTING_SVG,
    )
    .replace(
      /href="((?:README|obs-setup|vmix-setup|propresenter-setup|history)\.md)(#[^"]*)?"/g,
      (_m, file: string, hash: string | undefined) => {
        const route = GUIDE_LINKS[file];
        const base = route ? sitePath(route) : file;
        return `href="${base}${hash ?? ""}"`;
      },
    )
    .replace(
      /<a href="(https?:\/\/[^"]+)"/g,
      '<a href="$1" target="_blank" rel="noopener noreferrer"',
    )
    .replace(/<table>([\s\S]*?)<\/table>/g, '<div class="table-scroll"><table>$1</table></div>')
    .replace(/<ol>/g, '<ol class="guide-steps">');
}
