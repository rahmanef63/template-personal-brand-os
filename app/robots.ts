import type { MetadataRoute } from "next";
import { DEFAULT_SITE_CONFIG, TEMPLATE_SLUG } from "@/features/_app/site-config";
import { buildTemplatePaths } from "@/features/_shared/config/template-paths";

const AI_BOTS = ["GPTBot","OAI-SearchBot","ChatGPT-User","Google-Extended","CCBot","ClaudeBot","Claude-SearchBot","Claude-User","anthropic-ai","PerplexityBot","Perplexity-User","Applebot-Extended","Bytespider","FacebookBot","Meta-ExternalAgent","Amazonbot"];

export default function robots(): MetadataRoute.Robots {
  const paths = buildTemplatePaths(TEMPLATE_SLUG);
  return {
    rules: [
      { userAgent: "*", allow: paths.publicBase, disallow: paths.dashboardBase },
      ...AI_BOTS.map((userAgent) => ({
        userAgent,
        allow: paths.publicBase,
        disallow: paths.dashboardBase,
      })),
    ],
    sitemap: `${DEFAULT_SITE_CONFIG.baseUrl}/sitemap.xml`,
  };
}
