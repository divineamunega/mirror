import { defineConfig, fontProviders } from "astro/config";

const fallbacks = ["ui-sans-serif", "system-ui", "sans-serif"];

export default defineConfig({
  output: "static",
  // The GitHub Pages copy lives under /mirror/; Cloudflare Pages is at the root.
  base: process.env.SITE_BASE ?? "/",
  trailingSlash: "always",
  build: {
    format: "directory",
  },
  markdown: {
    syntaxHighlight: false,
  },
  // Downloaded at build time and served from the site itself, so a network
  // that can't reach a font host still gets the page.
  fonts: [
    {
      provider: fontProviders.google(),
      name: "Bricolage Grotesque",
      cssVariable: "--font-display",
      weights: ["500 800"],
      styles: ["normal"],
      subsets: ["latin", "latin-ext"],
      fallbacks,
      options: { experimental: { variableAxis: { opsz: [["12", "96"]] } } },
    },
    {
      provider: fontProviders.google(),
      name: "Open Sans",
      cssVariable: "--font-screen",
      weights: [400, 600, 700],
      styles: ["normal"],
      subsets: ["latin", "latin-ext"],
      fallbacks,
    },
    {
      provider: fontProviders.fontshare(),
      name: "Switzer",
      cssVariable: "--font-body",
      weights: [400, 500, 600],
      styles: ["normal"],
      fallbacks,
    },
  ],
});
