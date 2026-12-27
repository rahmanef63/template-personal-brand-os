// Probe the scoped web relay and Rust together. The TCP destination stays local,
// including when the browser-facing Host is a separately approved HTTPS origin.
import { get } from 'node:http';
const slug = process.env.PILOT_TEMPLATE;
if (!slug || !/^[a-z0-9-]+$/.test(slug)) process.exit(1);
const request = get({
  hostname: '127.0.0.1',
  port: process.env.PORT || 3000,
  path: '/api/' + slug + '/health',
  headers: { host: new URL(process.env.ORIGIN).host },
  timeout: 3500,
}, (response) => {
  let body = '';
  response.setEncoding('utf8');
  response.on('data', chunk => { body += chunk; if (body.length > 4096) request.destroy(); });
  response.on('end', () => {
    try {
      const status = JSON.parse(body);
      process.exit(response.statusCode === 200 && status.ok && status.runtime === 'rust' && status.service === slug ? 0 : 1);
    } catch {
      process.exit(1);
    }
  });
});
request.on('error', () => process.exit(1));
request.on('timeout', () => process.exit(1));
