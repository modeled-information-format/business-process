import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { defineConfig } from "astro/config";
import { unified } from "@astrojs/markdown-remark";
import starlight from "@astrojs/starlight";
import starlightLlmsTxt from "starlight-llms-txt";
import remarkRepoLinks from "./src/plugins/remark-repo-links.mjs";

// business-process documentation site: Astro + Starlight at the versions the
// organization's style guide pins, with llms.txt and the mif-brand stylesheet.
// Deployed to project Pages at /business-process. The pages are the repository's
// own docs/ tree, symlinked under src/content/docs (see src/content.config.ts).
// The demonstration under /demonstration/ is a static capture that
// `just site` writes into public/ before the build, and the pages under
// /records/ are written by demo/record_pages.py, one for each record.
const siteDir = dirname(fileURLToPath(import.meta.url));
const repoRoot = join(siteDir, "..");
const base = "/business-process";
const githubRepo = "https://github.com/modeled-information-format/business-process";

export default defineConfig({
  site: "https://modeled-information-format.github.io",
  base,
  // docs/ is symlinked into src/content/docs. Without preserveSymlinks, Vite
  // resolves a symlinked file to its real path under the repository root,
  // where the site's node_modules cannot be found.
  vite: { resolve: { preserveSymlinks: true } },
  markdown: {
    // The pages are written to read correctly on GitHub: links between them
    // end in .md and are relative to the file. This plugin turns each into the
    // route the site serves, and a link to a file outside the site into its
    // GitHub address. See src/plugins/remark-repo-links.mjs.
    processor: unified({
      remarkPlugins: [
        [
          remarkRepoLinks,
          {
            repoRoot,
            contentDir: join(siteDir, "src", "content", "docs"),
            base,
            githubRepo,
          },
        ],
      ],
    }),
  },
  integrations: [
    starlight({
      plugins: [starlightLlmsTxt()],
      title: "business-process",
      description:
        "Business processes as MIF records: collected from documents, interviews and logs, checked, questioned, compared with what happened, and opened in other tools.",
      customCss: ["./src/styles/mif-brand.css"],
      logo: {
        light: "./src/assets/logo-light.svg",
        dark: "./src/assets/logo-dark.svg",
        replacesTitle: true,
      },
      social: [{ icon: "github", label: "GitHub", href: githubRepo }],
      sidebar: [
        { label: "The demonstration", link: "/demonstration/", attrs: { target: "_blank" } },
        {
          label: "The records",
          items: [
            { label: "All four processes", link: "/records/" },
            { label: "Pay a supplier invoice", link: "/records/invoice/" },
            { label: "Release Tidepool", link: "/records/tidepool/" },
            { label: "Release mif-rs", link: "/records/release/" },
            { label: "Release in the organization", link: "/records/organization/" },
          ],
        },
        { label: "How-to guides", items: [{ autogenerate: { directory: "how-to" } }] },
        { label: "Reference", items: [{ autogenerate: { directory: "reference" } }] },
        {
          label: "Project",
          items: [
            { label: "The ontology", link: `${githubRepo}/blob/main/ontologies/business-process.ontology.yaml` },
            { label: "The plan", link: `${githubRepo}/blob/main/docs/plans/close-mif-gaps/plan.md` },
            { label: "Source on GitHub", link: githubRepo },
          ],
        },
        {
          label: "MIF ecosystem",
          items: [
            { label: "MIF home", link: "https://modeled-information-format.github.io/" },
            { label: "Ecosystem docs", link: "https://modeled-information-format.github.io/docs/" },
            { label: "mif-rs", link: "https://modeled-information-format.github.io/mif-rs/" },
            { label: "mif-retrieval", link: "https://mif-spec.dev/mif-rs/retrieval/" },
            { label: "mif-release", link: "https://modeled-information-format.github.io/mif-release/" },
            { label: "mif-docs", link: "https://modeled-information-format.github.io/mif-docs-plugin/" },
            { label: "Ontology corpus", link: "https://modeled-information-format.github.io/ontologies/" },
            { label: "Plugin marketplace", link: "https://modeled-information-format.github.io/claude-code-plugins/" },
            { label: "Structured MADR", link: "https://smadr.dev/" },
            { label: "Specification (mif-spec.dev)", link: "https://mif-spec.dev/introduction/" },
          ],
        },
      ],
    }),
  ],
});
