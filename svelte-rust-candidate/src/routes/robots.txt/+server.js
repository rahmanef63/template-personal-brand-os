import { origin } from '../../lib/server/api.js';

const AI_BOTS = ["GPTBot","OAI-SearchBot","ChatGPT-User","Google-Extended","CCBot","ClaudeBot","Claude-SearchBot","Claude-User","anthropic-ai","PerplexityBot","Perplexity-User","Applebot-Extended","Bytespider","FacebookBot","Meta-ExternalAgent","Amazonbot"];

const DISALLOW = ['Disallow: /admin', 'Disallow: /api/', 'Disallow: /setup', 'Disallow: /dashboard'];

export function GET() {
  const aiBlocks = AI_BOTS.map((bot) => ['User-agent: ' + bot, 'Allow: /', ...DISALLOW].join('\n'));
  const wildcard = ['User-agent: *', 'Allow: /', ...DISALLOW].join('\n');
  const body = [...aiBlocks, wildcard, 'Sitemap: ' + origin() + '/sitemap.xml', ''].join('\n\n');
  return new Response(body, {
    headers: { 'content-type': 'text/plain; charset=utf-8' },
  });
}
