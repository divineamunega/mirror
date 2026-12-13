import { defineCollection } from "astro:content";
import { glob } from "astro/loaders";

const guides = defineCollection({
  loader: glob({
    base: "../docs/user",
    pattern: "*.md",
  }),
});

export const collections = { guides };
