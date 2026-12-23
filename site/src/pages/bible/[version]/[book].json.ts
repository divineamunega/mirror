import type { APIRoute } from "astro";
import { readBook, VERSIONS, type Version } from "../../../lib/bible";

export function getStaticPaths() {
  return VERSIONS.flatMap((version) =>
    Array.from({ length: 66 }, (_, i) => ({
      params: { version: version.toLowerCase(), book: String(i + 1) },
      props: { version, book: i + 1 },
    })),
  );
}

export const GET: APIRoute = ({ props }) =>
  new Response(JSON.stringify(readBook(props.version as Version, props.book as number)), {
    headers: { "Content-Type": "application/json" },
  });
