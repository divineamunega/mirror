/** A path on this site, wherever it's hosted: `/guides/` or `/mirror/guides/`. */
export const sitePath = (path: `/${string}`): string =>
  import.meta.env.BASE_URL.replace(/\/$/, "") + path;
